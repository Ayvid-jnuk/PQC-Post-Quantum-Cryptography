use ace_core::{AlgorithmFamily, PolicyPosture, SecurityContext};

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
/// use ace_core::{
///     AlgorithmFamily, DataClassification, PolicyPosture, RetentionHorizon, SecurityContext,
/// };
/// use ace_engine::Policy;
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
