use serving_lib::JsonValue;

/// Ingress (record) hook: receives (tool_name, arguments), returns
/// (mutated_arguments, optional_state).  The returned arguments replace the
/// current arguments and feed the next ingress hook.  The state is keyed by
/// concern name and delivered only to that concern's egress hook.
pub type IngressHook = Box<
    dyn Fn(&str, JsonValue) -> Result<(JsonValue, Option<JsonValue>), Box<dyn std::error::Error + Send + Sync>>
        + Send
        + Sync,
>;
