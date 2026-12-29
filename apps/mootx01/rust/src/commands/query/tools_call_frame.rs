use crate::core::build_frame::build_frame;

pub(crate) fn tools_call_frame(verb: &str, arguments: &serde_json::Value) -> String {
    build_frame(
        2,
        "tools/call",
        &serde_json::json!({"name": format!("moot_{verb}"), "arguments": arguments}),
    )
}

#[cfg(test)]
#[path = "tools_call_frame_tests.rs"]
mod tests;
