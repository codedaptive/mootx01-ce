use serde_json::Value;

use super::{is_error_result, Outcome, Transport, TOOL_ERROR};

/// `rpc`: the escape hatch — one caller-authored JSON-RPC frame in, one frame
/// out. The frame's ORIGINAL BYTES are sent verbatim — no re-encoding of
/// caller bytes. A notification (no `id`) produces empty stdout, exit
/// 0. A response frame is printed whole via serialize_stdout.
///
/// Response exit mapping:
/// - JSON-RPC `error` member → exit 1, stdout = the RESPONSE FRAME ITSELF
///   via serialize_stdout (NOT the ok:false shape; this
///   asymmetry is deliberate: the frame is already machine-parseable and
///   carries the protocol-level error detail).
/// - result.isError true → exit 2.
/// - Otherwise → exit 0.
pub fn rpc_engine(frame_str: &str, transport: &mut Transport) -> Outcome {
    // Parse to validate it's a JSON object and extract the id.
    let frame_val: Value = match serde_json::from_str::<Value>(frame_str) {
        Ok(v) if v.is_object() => v,
        _ => return Outcome::usage_error("rpc frame is not a JSON object"),
    };
    let expect_id = frame_val.get("id").cloned();

    // Send the ORIGINAL BYTES verbatim.
    let response = match (transport.send)(frame_str.as_bytes(), expect_id.as_ref()) {
        Err(e) => return Outcome::failure(&e),
        Ok(None) => {
            // Notification: empty stdout, exit 0.
            return Outcome { stdout: None, code: 0 };
        }
        Ok(Some(r)) => r,
    };

    let code = if response.get("error").is_some() {
        1
    } else if response.get("result")
        .filter(|r| is_error_result(r))
        .is_some()
    {
        TOOL_ERROR
    } else {
        0
    };
    // rpc response: stdout is the response FRAME ITSELF via serialize_stdout,
    // even for error-member responses. This differs from Outcome::failure
    // which uses the ok:false shape. The deliberate asymmetry: rpc callers
    // expect the raw protocol frame, not a botLink-shaped error envelope.
    Outcome { stdout: Some(response), code }
}
