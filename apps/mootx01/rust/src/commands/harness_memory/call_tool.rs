use super::*;
use crate::core::build_frame::build_frame;

/// POST one JSON-RPC 2.0 `tools/call` frame to the estate daemon.
///
/// `tool_name` is the ARIA tool name (`moot_file_memory`, `moot_memory_get`,
/// `moot_memory_list`, …). `args` is the tool's `arguments` object.
/// Returns the parsed body when the daemon accepted the call. A refusal is an
/// `Err(Refused)` even though it arrives as HTTP 200: a refused `moot_memory_list`
/// is never an empty wing, and a refused `moot_file_memory` is never a filed row.
pub(super) fn call_tool(daemon: &dyn DaemonHttp, port: u16, tool_name: &str, args: Value) -> Result<Value, DaemonCallError> {
    let bytes = build_frame(1, "tools/call", &json!({"name": tool_name, "arguments": args})).into_bytes();
    let (status, body) = daemon
        .post_frame(port, &bytes)
        .map_err(|e| DaemonCallError::Transport(e.to_string()))?;
    if status != 200 {
        let msg = String::from_utf8_lossy(&body).into_owned();
        return Err(DaemonCallError::Transport(format!("daemon returned HTTP {status}: {msg}")));
    }
    let resp = serde_json::from_slice::<Value>(&body).map_err(|e| DaemonCallError::Transport(e.to_string()))?;
    if let Some(err) = resp.get("error") {
        return Err(DaemonCallError::Refused {
            code: "rpc_error".to_string(),
            message: err["message"].as_str().unwrap_or("").to_string(),
        });
    }
    let result = &resp["result"];
    let refusal = result.pointer("/structuredContent/error");
    if refusal.is_some() || result["isError"].as_bool() == Some(true) {
        let code = refusal.and_then(|e| e["code"].as_str()).unwrap_or("").to_string();
        let message = refusal
            .and_then(|e| e["message"].as_str())
            .or_else(|| result.pointer("/content/0/text").and_then(|t| t.as_str()))
            .unwrap_or("")
            .to_string();
        return Err(DaemonCallError::Refused { code, message });
    }
    Ok(resp)
}
