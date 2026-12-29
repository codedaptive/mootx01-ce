use serde_json::Value as SjValue;

use serving_lib::JsonValue;

/// Transform egress hook: receives (tool_name, result, optional_state),
/// returns a new result.  Cannot halt the chain.
pub type TransformHook = Box<
    dyn Fn(&str, SjValue, Option<&JsonValue>) -> Result<SjValue, Box<dyn std::error::Error + Send + Sync>>
        + Send
        + Sync,
>;
