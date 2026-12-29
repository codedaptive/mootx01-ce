use serde_json::Value as SjValue;

use serving_lib::JsonValue;

use super::V2EgressDecision;

/// Gate egress hook: receives (tool_name, result, optional_state), returns a
/// decision.  A `Halt` decision ends the chain immediately.
pub type GateHook = Box<
    dyn Fn(&str, SjValue, Option<&JsonValue>) -> Result<V2EgressDecision, Box<dyn std::error::Error + Send + Sync>>
        + Send
        + Sync,
>;
