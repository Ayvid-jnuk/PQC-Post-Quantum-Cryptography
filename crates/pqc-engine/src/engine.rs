use pqc_core::{
    AlgorithmClass, AlgorithmDescriptor, AlgorithmFamily, PolicyPosture, SecurityContext,
};
use pqc_pqc::{Provider, ProviderOperations};
use pqc_time::TemporalContext;

use crate::{EngineError, Policy, TemporalPolicy};

/// A successful policy-driven algorithm selection.
///
/// A selection is a metadata decision only. It does not imply that any
/// cryptographic operation has been performed or that the selected provider's
/// cryptographic implementation is correct or secure. `executable_operations`
/// is the selected available provider's declared operation set for the chosen
/// algorithm; an empty set means no operation is claimed to be executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    algorithm: AlgorithmDescriptor,
    posture: PolicyPosture,
    executable_operations: ProviderOperations,
}

impl Selection {
    const fn new(
        algorithm: AlgorithmDescriptor,
        posture: PolicyPosture,
        executable_operations: ProviderOperations,
    ) -> Self {
        Self {
            algorithm,
            posture,
            executable_operations,
        }
    }

    /// Returns the selected algorithm's declared descriptor.
    pub const fn algorithm(&self) -> &AlgorithmDescriptor {
        &self.algorithm
    }

    /// Returns the posture under which the algorithm was selected.
    pub const fn posture(&self) -> PolicyPosture {
        self.posture
    }

    /// Returns the operations declared by the selected available provider for
    /// the selected algorithm.
    ///
    /// Metadata-only providers declare no operations, so this set is empty. A
    /// non-empty set is still an adapter declaration, not runtime verification
    /// that an operation will succeed or is secure.
    pub const fn executable_operations(&self) -> ProviderOperations {
        self.executable_operations
    }
}

/// Adaptive orchestration boundary for PQC.
///
/// The engine owns a [`Provider`] catalog and a metadata [`StateStore`]. In the
/// current foundation it provides deterministic algorithm selection; it does
/// not execute cryptographic operations.
///
/// [`StateStore`]: pqc_state::StateStore
///
/// # Selection contract
///
/// For a request `(family, context, policy)`:
///
/// 1. The policy maps `(context, family)` to a [`PolicyPosture`].
/// 2. Candidates are descriptors from the provider catalog that match `family`,
///    have [`AlgorithmStatus::Active`](pqc_core::AlgorithmStatus::Active), and
///    whose class is permitted by [`PolicyPosture::allows`].
/// 3. Candidates are ranked by descending class priority (relevant for
///    [`PolicyPosture::PostQuantumPreferred`], where `PostQuantum` > `Hybrid` >
///    `Classical`, and for [`PolicyPosture::HybridPreferred`], where `Hybrid` >
///    `PostQuantum` > `Classical`), then descending declared
///    [`SecurityCategory`] (an absent category ranks below category 1), then
///    ascending [`AlgorithmId`].
/// 4. The first candidate is returned. If there are none, the engine returns
///    [`EngineError::NoEligibleAlgorithm`].
///
/// The result is deterministic for identical catalog contents regardless of
/// catalog order. Deprecated and candidate entries are never selected.
///
/// [`SecurityCategory`]: pqc_core::SecurityCategory
/// [`AlgorithmId`]: pqc_core::AlgorithmId
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Engine<P, S> {
    provider: P,
    state: S,
}

impl<P, S> Engine<P, S> {
    /// Creates an engine from a provider catalog and metadata state store.
    pub const fn new(provider: P, state: S) -> Self {
        Self { provider, state }
    }

    /// Returns the provider catalog.
    pub const fn provider(&self) -> &P {
        &self.provider
    }

    /// Returns the metadata state store.
    pub const fn state(&self) -> &S {
        &self.state
    }

    /// Returns a mutable reference to the metadata state store.
    pub fn state_mut(&mut self) -> &mut S {
        &mut self.state
    }
}

impl<P: Provider, S> Engine<P, S> {
    /// Selects one eligible algorithm for `family` under `context` and `policy`.
    ///
    /// The policy is always evaluated, even if the catalog is empty, so the
    /// returned error reports the posture that was applied.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::ProviderUnavailable`] if the provider declared
    /// itself unavailable, or [`EngineError::NoEligibleAlgorithm`] if the
    /// catalog contains no `Active` descriptor for `family` whose class is
    /// permitted by the posture produced by `policy`.
    pub fn select_algorithm(
        &self,
        family: AlgorithmFamily,
        context: &SecurityContext,
        policy: &dyn Policy,
    ) -> Result<Selection, EngineError> {
        let posture = policy.posture(context, family);
        let (algorithm, executable_operations) =
            select_from_provider(&self.provider, family, posture)?;
        Ok(Selection::new(algorithm, posture, executable_operations))
    }

    /// Selects one eligible algorithm using a temporal policy.
    ///
    /// `temporal` is a validated [`TemporalContext`] produced by the pure
    /// `pqc-time` coordinator. Temporal validation (missing timestamp, clock
    /// drift, rollback, and epoch membership) happens before this method is
    /// reached; a caller that cannot obtain a `TemporalContext` must fail
    /// closed and not call this method.
    ///
    /// Selection filtering and ranking are identical to
    /// [`Engine::select_algorithm`], with the posture obtained from `policy`
    /// using `context`, `family`, and `temporal`.
    ///
    /// # Errors
    ///
    /// Returns [`EngineError::ProviderUnavailable`] if the provider declared
    /// itself unavailable, or [`EngineError::NoEligibleAlgorithm`] if the
    /// catalog contains no `Active` descriptor for `family` whose class is
    /// permitted by the posture produced by `policy`.
    pub fn select_algorithm_at(
        &self,
        family: AlgorithmFamily,
        context: &SecurityContext,
        temporal: &TemporalContext,
        policy: &dyn TemporalPolicy,
    ) -> Result<Selection, EngineError> {
        let posture = policy.posture(context, family, temporal);
        let (algorithm, executable_operations) =
            select_from_provider(&self.provider, family, posture)?;
        Ok(Selection::new(algorithm, posture, executable_operations))
    }
}

fn select_from_provider<P: Provider>(
    provider: &P,
    family: AlgorithmFamily,
    posture: PolicyPosture,
) -> Result<(AlgorithmDescriptor, ProviderOperations), EngineError> {
    if !provider.availability().is_available() {
        return Err(EngineError::ProviderUnavailable {
            provider_id: provider.provider_id().to_owned(),
        });
    }

    let mut candidates: Vec<&AlgorithmDescriptor> = provider
        .descriptors()
        .iter()
        .filter(|descriptor| {
            descriptor.family() == family
                && descriptor.status().is_selectable()
                && posture.allows(descriptor.class())
        })
        .collect();

    candidates.sort_by(|left, right| {
        class_rank(posture, right.class())
            .cmp(&class_rank(posture, left.class()))
            .then_with(|| category_rank(right).cmp(&category_rank(left)))
            .then_with(|| left.id().cmp(right.id()))
    });

    let algorithm = candidates
        .first()
        .copied()
        .cloned()
        .ok_or(EngineError::NoEligibleAlgorithm { family, posture })?;
    let executable_operations = provider.operation_capabilities(algorithm.id());
    Ok((algorithm, executable_operations))
}

const fn class_rank(posture: PolicyPosture, class: AlgorithmClass) -> u8 {
    match posture {
        PolicyPosture::PostQuantumPreferred => match class {
            AlgorithmClass::PostQuantum => 3,
            AlgorithmClass::Hybrid => 2,
            AlgorithmClass::Classical => 1,
            _ => 0,
        },
        PolicyPosture::HybridPreferred => match class {
            AlgorithmClass::Hybrid => 3,
            AlgorithmClass::PostQuantum => 2,
            AlgorithmClass::Classical => 1,
            _ => 0,
        },
        // Every other posture permits only a single class, so the rank is
        // irrelevant after filtering. Unknown future postures are filtered by
        // PolicyPosture::allows and keep a neutral rank.
        _ => 1,
    }
}

const fn category_rank(descriptor: &AlgorithmDescriptor) -> u8 {
    match descriptor.category() {
        Some(category) => category.level(),
        None => 0,
    }
}
