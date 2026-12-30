use pqc_core::{AlgorithmFamily, PolicyPosture, SecurityContext};
use pqc_time::TemporalContext;

/// Maps request context and algorithm family to a policy posture.
///
/// Implementations should be deterministic, side-effect free, and independent
/// of ambient state such as clocks or network services. These properties are
/// conventions for now; they are not enforced by the type system.
///
/// A blanket implementation is provided for closures with the signature
/// `Fn(&SecurityContext, AlgorithmFamily) -> PolicyPosture`.
///
/// # Examples
///
/// ```
/// use pqc_core::{
///     AlgorithmFamily, DataClassification, PolicyPosture, RetentionHorizon, SecurityContext,
/// };
/// use pqc_engine::Policy;
///
/// let policy = |context: &SecurityContext, _family: AlgorithmFamily| {
///     if matches!(
///         context.retention(),
///         RetentionHorizon::LongTerm | RetentionHorizon::Archive
///     ) {
///         PolicyPosture::HybridRequired
///     } else {
///         PolicyPosture::PostQuantumPreferred
///     }
/// };
///
/// let long_term = SecurityContext::new(
///     DataClassification::Confidential,
///     RetentionHorizon::LongTerm,
/// );
/// assert_eq!(
///     policy.posture(&long_term, AlgorithmFamily::KeyEncapsulation),
///     PolicyPosture::HybridRequired,
/// );
/// ```
pub trait Policy {
    /// Returns the posture that applies to `context` and `family`.
    fn posture(&self, context: &SecurityContext, family: AlgorithmFamily) -> PolicyPosture;
}

impl<F> Policy for F
where
    F: Fn(&SecurityContext, AlgorithmFamily) -> PolicyPosture,
{
    fn posture(&self, context: &SecurityContext, family: AlgorithmFamily) -> PolicyPosture {
        self(context, family)
    }
}

/// Maps request context, algorithm family, and validated temporal context to a
/// policy posture.
///
/// This is the temporal counterpart of [`Policy`]. The [`TemporalContext`]
/// supplied by the engine has already passed missing-time, drift, rollback,
/// and epoch-schedule validation in `pqc-time`, so implementations can depend
/// on an explicit epoch or timestamp without reading a clock. Implementations
/// must remain deterministic and must not derive secret material from time;
/// time is public scheduling input only.
///
/// A blanket implementation is provided for closures with the signature
/// `Fn(&SecurityContext, AlgorithmFamily, &TemporalContext) -> PolicyPosture`.
///
/// # Examples
///
/// ```
/// use pqc_core::{
///     AlgorithmFamily, DataClassification, PolicyPosture, RetentionHorizon, SecurityContext,
/// };
/// use pqc_engine::TemporalPolicy;
/// use pqc_time::{
///     ClockPolicy, Epoch, EpochId, EpochSchedule, TemporalContext, TemporalCoordinator,
///     TemporalRequest, Timestamp, ValidityWindow,
/// };
///
/// let schedule = EpochSchedule::new([Epoch::new(
///     EpochId::new("pq-mandate").unwrap(),
///     ValidityWindow::new(Timestamp::from_unix_seconds(0), None).unwrap(),
/// )])
/// .unwrap();
/// let mut coordinator = TemporalCoordinator::new(schedule, ClockPolicy::strict());
/// let temporal = coordinator
///     .evaluate(&TemporalRequest::at(Timestamp::from_unix_seconds(10)))
///     .unwrap();
///
/// let policy = |_context: &SecurityContext,
///               _family: AlgorithmFamily,
///               temporal: &TemporalContext| {
///     if temporal.epoch().as_str() == "pq-mandate" {
///         PolicyPosture::HybridRequired
///     } else {
///         PolicyPosture::PostQuantumPreferred
///     }
/// };
/// let context = SecurityContext::new(
///     DataClassification::Confidential,
///     RetentionHorizon::ShortTerm,
/// );
/// assert_eq!(
///     policy.posture(&context, AlgorithmFamily::KeyEncapsulation, &temporal),
///     PolicyPosture::HybridRequired,
/// );
/// ```
pub trait TemporalPolicy {
    /// Returns the posture that applies to `context`, `family`, and the
    /// validated `temporal` context.
    fn posture(
        &self,
        context: &SecurityContext,
        family: AlgorithmFamily,
        temporal: &TemporalContext,
    ) -> PolicyPosture;
}

impl<F> TemporalPolicy for F
where
    F: Fn(&SecurityContext, AlgorithmFamily, &TemporalContext) -> PolicyPosture,
{
    fn posture(
        &self,
        context: &SecurityContext,
        family: AlgorithmFamily,
        temporal: &TemporalContext,
    ) -> PolicyPosture {
        self(context, family, temporal)
    }
}
