//! Integration tests for deterministic temporal coordination.

use std::str::FromStr;

use ace_time::{
    ClockPolicy, Duration, Epoch, EpochId, EpochSchedule, TemporalCoordinator, TemporalError,
    TemporalRequest, Timestamp, ValidityWindow, WindowState,
};

fn ts(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(seconds)
}

fn epoch_id(value: &str) -> EpochId {
    EpochId::new(value).unwrap()
}

fn window(start: i64, end: Option<i64>) -> ValidityWindow {
    ValidityWindow::new(ts(start), end.map(ts)).unwrap()
}

fn epoch(id: &str, start: i64, end: Option<i64>) -> Epoch {
    Epoch::new(epoch_id(id), window(start, end))
}

fn schedule() -> EpochSchedule {
    EpochSchedule::new([
        epoch("classical-era", 0, Some(100)),
        epoch("migration-era", 100, Some(200)),
        epoch("pq-mandate", 200, None),
    ])
    .unwrap()
}

#[test]
fn timestamp_and_duration_arithmetic_is_checked() {
    assert_eq!(ts(10).unix_seconds(), 10);
    assert_eq!(ts(10).to_string(), "10");
    assert_eq!(Duration::from_secs(5).as_secs(), 5);
    assert_eq!(Duration::ZERO.as_secs(), 0);
    assert_eq!(ts(10).checked_add(Duration::from_secs(5)), Some(ts(15)));
    assert_eq!(ts(10).checked_sub(Duration::from_secs(5)), Some(ts(5)));
    assert_eq!(
        Timestamp::from_unix_seconds(i64::MAX).checked_add(Duration::from_secs(1)),
        None
    );
    assert_eq!(
        Timestamp::from_unix_seconds(i64::MIN).checked_sub(Duration::from_secs(1)),
        None
    );
    assert_eq!(ts(0).checked_add(Duration::from_secs(u64::MAX)), None);
}

#[test]
fn validity_window_boundaries_are_half_open() {
    let closed = window(10, Some(20));

    assert_eq!(closed.state_at(ts(9)), WindowState::BeforeStart);
    assert_eq!(closed.state_at(ts(10)), WindowState::Active);
    assert_eq!(closed.state_at(ts(19)), WindowState::Active);
    assert_eq!(closed.state_at(ts(20)), WindowState::Expired);
    assert_eq!(closed.state_at(ts(21)), WindowState::Expired);
    assert!(closed.contains(ts(10)));
    assert!(!closed.contains(ts(20)));

    let open = window(10, None);
    assert_eq!(open.state_at(ts(9)), WindowState::BeforeStart);
    assert_eq!(open.state_at(ts(10)), WindowState::Active);
    assert_eq!(open.state_at(ts(i64::MAX)), WindowState::Active);
}

#[test]
fn validity_window_grace_period_is_explicit_and_half_open() {
    let closed = window(10, Some(20));
    let grace = Duration::from_secs(5);

    assert_eq!(
        closed.state_with_grace(ts(9), grace),
        WindowState::BeforeStart
    );
    assert_eq!(closed.state_with_grace(ts(19), grace), WindowState::Active);
    assert_eq!(closed.state_with_grace(ts(20), grace), WindowState::Grace);
    assert_eq!(closed.state_with_grace(ts(24), grace), WindowState::Grace);
    assert_eq!(closed.state_with_grace(ts(25), grace), WindowState::Expired);
    assert_eq!(
        closed.state_with_grace(ts(20), Duration::ZERO),
        WindowState::Expired
    );

    let open = window(10, None);
    assert_eq!(open.state_with_grace(ts(1_000), grace), WindowState::Active);
}

#[test]
fn invalid_windows_are_rejected() {
    for end in [9, 10] {
        assert_eq!(
            ValidityWindow::new(ts(10), Some(ts(end))),
            Err(TemporalError::InvalidWindow {
                start: ts(10),
                end: ts(end),
            })
        );
    }
}

#[test]
fn epoch_ids_are_validated() {
    assert_eq!(epoch_id("pq-mandate").as_str(), "pq-mandate");
    assert_eq!(
        EpochId::from_str("migration-era").unwrap(),
        epoch_id("migration-era")
    );
    assert_eq!(EpochId::try_from("legacy").unwrap(), epoch_id("legacy"));

    for invalid in ["", "PQ", "has space", "under_score", "slash/name"] {
        assert!(
            matches!(
                EpochId::new(invalid),
                Err(TemporalError::InvalidEpochId { .. })
            ),
            "expected {invalid:?} to be rejected"
        );
    }
    let too_long = "e".repeat(EpochId::MAX_LEN + 1);
    assert!(matches!(
        EpochId::new(too_long),
        Err(TemporalError::InvalidEpochId { .. })
    ));
}

#[test]
fn epoch_schedule_boundaries_are_exclusive_at_end() {
    let schedule = schedule();

    assert_eq!(schedule.epoch_at(ts(-1)), None);
    assert_eq!(
        schedule.epoch_at(ts(0)).unwrap().id().as_str(),
        "classical-era"
    );
    assert_eq!(
        schedule.epoch_at(ts(99)).unwrap().id().as_str(),
        "classical-era"
    );
    assert_eq!(
        schedule.epoch_at(ts(100)).unwrap().id().as_str(),
        "migration-era"
    );
    assert_eq!(
        schedule.epoch_at(ts(199)).unwrap().id().as_str(),
        "migration-era"
    );
    assert_eq!(
        schedule.epoch_at(ts(200)).unwrap().id().as_str(),
        "pq-mandate"
    );
    assert_eq!(
        schedule.epoch_at(ts(100_000)).unwrap().id().as_str(),
        "pq-mandate"
    );
}

#[test]
fn gaps_between_epochs_fail_closed() {
    let schedule =
        EpochSchedule::new([epoch("first", 0, Some(10)), epoch("second", 20, Some(30))]).unwrap();

    assert!(schedule.epoch_at(ts(15)).is_none());
}

#[test]
fn invalid_epoch_schedules_are_rejected() {
    assert_eq!(EpochSchedule::new([]), Err(TemporalError::EmptySchedule));

    assert_eq!(
        EpochSchedule::new([epoch("same", 0, Some(10)), epoch("same", 10, Some(20))]),
        Err(TemporalError::DuplicateEpochId(epoch_id("same")))
    );

    assert_eq!(
        EpochSchedule::new([epoch("later", 10, Some(20)), epoch("earlier", 0, Some(10))]),
        Err(TemporalError::OutOfOrderEpochs {
            previous: epoch_id("later"),
            next: epoch_id("earlier"),
        })
    );

    assert_eq!(
        EpochSchedule::new([epoch("first", 0, Some(10)), epoch("overlap", 9, Some(20))]),
        Err(TemporalError::OverlappingEpochs {
            previous: epoch_id("first"),
            next: epoch_id("overlap"),
        })
    );

    assert_eq!(
        EpochSchedule::new([epoch("open", 0, None), epoch("later", 10, None)]),
        Err(TemporalError::OverlappingEpochs {
            previous: epoch_id("open"),
            next: epoch_id("later"),
        })
    );
}

#[test]
fn coordinator_resolves_epochs_and_tracks_last_accepted() {
    let mut coordinator = TemporalCoordinator::new(schedule(), ClockPolicy::strict());
    assert_eq!(coordinator.last_accepted(), None);

    let first = coordinator.evaluate(&TemporalRequest::at(ts(50))).unwrap();
    assert_eq!(first.timestamp(), ts(50));
    assert_eq!(first.epoch().as_str(), "classical-era");
    assert_eq!(coordinator.last_accepted(), Some(ts(50)));

    let boundary = coordinator.evaluate(&TemporalRequest::at(ts(100))).unwrap();
    assert_eq!(boundary.epoch().as_str(), "migration-era");

    let mandate = coordinator.evaluate(&TemporalRequest::at(ts(200))).unwrap();
    assert_eq!(mandate.epoch().as_str(), "pq-mandate");

    // Equal timestamps do not move time backward and are accepted.
    let repeat = coordinator.evaluate(&TemporalRequest::at(ts(200))).unwrap();
    assert_eq!(repeat, mandate);
}

#[test]
fn missing_timestamp_fails_closed_without_advancing_state() {
    let mut coordinator = TemporalCoordinator::new(schedule(), ClockPolicy::strict());
    coordinator.evaluate(&TemporalRequest::at(ts(50))).unwrap();

    let error = coordinator
        .evaluate(&TemporalRequest::missing().with_expected(ts(100)))
        .unwrap_err();
    assert_eq!(error, TemporalError::MissingTimestamp);
    assert_eq!(coordinator.last_accepted(), Some(ts(50)));

    let next = coordinator.evaluate(&TemporalRequest::at(ts(100))).unwrap();
    assert_eq!(next.epoch().as_str(), "migration-era");
}

#[test]
fn clock_rollback_fails_closed_without_advancing_state() {
    let mut coordinator = TemporalCoordinator::new(schedule(), ClockPolicy::strict());
    coordinator.evaluate(&TemporalRequest::at(ts(150))).unwrap();

    let error = coordinator
        .evaluate(&TemporalRequest::at(ts(149)))
        .unwrap_err();
    assert_eq!(
        error,
        TemporalError::ClockRollback {
            last_accepted: ts(150),
            observed: ts(149),
        }
    );
    assert_eq!(coordinator.last_accepted(), Some(ts(150)));

    // A rollback into an earlier epoch is also rejected.
    let error = coordinator
        .evaluate(&TemporalRequest::at(ts(50)))
        .unwrap_err();
    assert!(matches!(error, TemporalError::ClockRollback { .. }));

    // Time can still advance after the rejection.
    let next = coordinator.evaluate(&TemporalRequest::at(ts(151))).unwrap();
    assert_eq!(next.timestamp(), ts(151));
}

#[test]
fn clock_drift_is_checked_against_expected_timestamp() {
    let policy = ClockPolicy::with_max_drift(Duration::from_secs(5));
    let mut coordinator = TemporalCoordinator::new(schedule(), policy);
    assert_eq!(policy.max_drift(), Duration::from_secs(5));

    let within = coordinator
        .evaluate(&TemporalRequest::at(ts(105)).with_expected(ts(100)))
        .unwrap();
    assert_eq!(within.timestamp(), ts(105));
    assert_eq!(within.epoch().as_str(), "migration-era");

    let at_limit = coordinator
        .evaluate(&TemporalRequest::at(ts(110)).with_expected(ts(105)))
        .unwrap();
    assert_eq!(at_limit.timestamp(), ts(110));

    let error = coordinator
        .evaluate(&TemporalRequest::at(ts(120)).with_expected(ts(110)))
        .unwrap_err();
    assert_eq!(
        error,
        TemporalError::ClockDriftExceeded {
            observed: ts(120),
            expected: ts(110),
            max_drift: Duration::from_secs(5),
        }
    );
    assert_eq!(coordinator.last_accepted(), Some(ts(110)));
}

#[test]
fn backward_drift_beyond_tolerance_fails_even_before_rollback_check() {
    let policy = ClockPolicy::with_max_drift(Duration::from_secs(5));
    let mut coordinator = TemporalCoordinator::new(schedule(), policy);

    let error = coordinator
        .evaluate(&TemporalRequest::at(ts(90)).with_expected(ts(100)))
        .unwrap_err();
    assert_eq!(
        error,
        TemporalError::ClockDriftExceeded {
            observed: ts(90),
            expected: ts(100),
            max_drift: Duration::from_secs(5),
        }
    );
    assert_eq!(coordinator.last_accepted(), None);
}

#[test]
fn strict_policy_rejects_any_drift_when_expected_is_supplied() {
    let mut coordinator = TemporalCoordinator::new(schedule(), ClockPolicy::strict());

    let exact = coordinator
        .evaluate(&TemporalRequest::at(ts(100)).with_expected(ts(100)))
        .unwrap();
    assert_eq!(exact.timestamp(), ts(100));

    let error = coordinator
        .evaluate(&TemporalRequest::at(ts(101)).with_expected(ts(100)))
        .unwrap_err();
    assert!(matches!(error, TemporalError::ClockDriftExceeded { .. }));
}

#[test]
fn out_of_schedule_timestamp_fails_closed_without_advancing_state() {
    let mut coordinator = TemporalCoordinator::new(schedule(), ClockPolicy::strict());

    let error = coordinator
        .evaluate(&TemporalRequest::at(ts(-1)))
        .unwrap_err();
    assert_eq!(error, TemporalError::OutsideSchedule { timestamp: ts(-1) });
    assert_eq!(coordinator.last_accepted(), None);

    coordinator.evaluate(&TemporalRequest::at(ts(250))).unwrap();
    let gap_schedule =
        EpochSchedule::new([epoch("first", 0, Some(10)), epoch("second", 20, Some(30))]).unwrap();
    let mut gap_coordinator = TemporalCoordinator::new(gap_schedule, ClockPolicy::strict());
    assert_eq!(
        gap_coordinator.evaluate(&TemporalRequest::at(ts(15))),
        Err(TemporalError::OutsideSchedule { timestamp: ts(15) })
    );
    assert_eq!(gap_coordinator.last_accepted(), None);
}

#[test]
fn errors_have_deterministic_display_text() {
    assert_eq!(
        TemporalError::MissingTimestamp.to_string(),
        "temporal evaluation requires an explicit timestamp"
    );
    assert!(
        TemporalError::OutsideSchedule { timestamp: ts(5) }
            .to_string()
            .contains("outside")
    );
}
