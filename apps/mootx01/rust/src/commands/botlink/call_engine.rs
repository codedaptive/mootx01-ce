use serde_json::Value;

use super::{build_frame, is_error_result, Outcome, Transport};

/// `call`: one `tools/call moot_<verb>`. Stdout is the RAW MCP result object
/// (with `content` and `isError`) — never unwrapped. Exit 0/2 by `isError`.
pub fn call_engine(verb: &str, arguments: Value, transport: &mut Transport) -> Outcome {
    let frame = build_frame(2, "tools/call", &serde_json::json!({
        "name": format!("moot_{verb}"),
        "arguments": arguments
    }));
    let expect_id = Value::Number(2.into());
    match (transport.send)(frame.as_bytes(), Some(&expect_id)) {
        Err(e) => Outcome::failure(&e),
        Ok(None) => Outcome::failure("no response received"),
        Ok(Some(obj)) => {
            if let Some(err) = obj.get("error") {
                return Outcome::failure(&format!("tool error: {err}"));
            }
            match obj.get("result").and_then(|v| if v.is_object() { Some(v) } else { None }) {
                None => Outcome::failure("no result field in tools/call response"),
                Some(result) => {
                    if is_error_result(result) {
                        Outcome::tool_error(result.clone())
                    } else {
                        Outcome::ok(result.clone())
                    }
                }
            }
        }
    }
}
