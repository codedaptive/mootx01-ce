use std::collections::{HashMap, HashSet};

use serving_lib::JsonValue;

use super::V2HookFailure;

/// Result of running the ingress chain.
pub struct V2IngressOutcome {
    /// The final arguments after all successful ingress mutations.
    pub arguments: JsonValue,
    /// Per-concern state keyed by concern name.  Only present for concerns
    /// whose ingress hook succeeded and returned `Some` state.
    pub state: HashMap<String, JsonValue>,
    /// Names of concerns whose ingress hook returned `Err`.
    pub failed_concerns: HashSet<String>,
    /// Failure records in hook-execution order.
    pub failures: Vec<V2HookFailure>,
}
