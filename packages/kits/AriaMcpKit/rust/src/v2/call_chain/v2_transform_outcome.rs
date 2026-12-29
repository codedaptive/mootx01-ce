use serving_lib::JsonValue;

use super::V2HookFailure;

/// Result of running the pre-decode transform chain.
pub struct V2TransformOutcome {
    /// The arguments after all successful transform mutations.
    pub arguments: JsonValue,
    /// Failure records in hook-execution order.
    pub failures: Vec<V2HookFailure>,
}
