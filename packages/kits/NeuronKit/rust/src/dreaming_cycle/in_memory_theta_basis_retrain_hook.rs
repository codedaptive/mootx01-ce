// dreaming_cycle/in_memory_theta_basis_retrain_hook.rs
//
// The `InMemoryThetaBasisRetrainHook` struct.

/// In-memory `ThetaBasisRetrainHook` for tests. Records retrain calls without
/// touching a live Corpus.
#[derive(Default)]
pub struct InMemoryThetaBasisRetrainHook {
    /// Timestamps (epoch-seconds) of successful `retrain()` calls, in call order.
    pub retrain_calls: Vec<f64>,
    /// Inject a retrain error without recording a successful call.
    pub error_on_retrain: bool,
    /// Inject an incomplete, non-error retrain (`Ok(false)`).
    pub degraded_on_retrain: bool,
}
