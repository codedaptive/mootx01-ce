use serde_json::Value as SjValue;

use super::{V2HaltReason, V2HookFailure};

/// Result of running the egress chain.
pub struct V2EgressOutcome {
    /// The final result after all egress hooks ran (or the chain halted).
    pub result: SjValue,
    /// Whether and why the egress chain was cut short.
    pub halt: V2HaltReason,
    /// Failure records in hook-execution order.
    pub failures: Vec<V2HookFailure>,
}
