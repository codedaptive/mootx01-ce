use crate::bridge::{BridgeServer, FrameDisposition, INVALID_REQUEST_CODE, PARSE_ERROR_CODE};
use serde_json::Value;

impl BridgeServer {
    /// Classifies one raw client line into the bridge's three frame dispositions.
    ///
    /// The envelope test mirrors `JSONRPCRequest::decode` in AriaMcpKit exactly: an
    /// object, `jsonrpc` equal to the string `"2.0"`, and a string `method`. Failing
    /// the JSON parse is `parseError`; parsing but failing the envelope test is
    /// `invalidRequest`.
    /// The backends draw the same line, so a frame refused here receives the same
    /// answer it would have received had it been forwarded, minus the
    /// desynchronization. Collapsing the two codes into one would tell a client
    /// "bad JSON" when the JSON was fine and only the envelope was wrong.
    ///
    /// `id` is deliberately tested for PRESENCE, not for non-null: JSON-RPC 2.0
    /// permits an id to be a string, a number, or null, and an explicit
    /// `"id": null` is a request, not a notification.
    ///
    /// Pure and `pub` for direct unit testing without a live `BridgeServer`.
    pub fn classify_frame(line: &str) -> FrameDisposition {
        let parsed: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => {
                return FrameDisposition::Reject {
                    code: PARSE_ERROR_CODE,
                    message: "Parse error: client frame is not valid JSON".to_string(),
                }
            }
        };
        // A non-object (bare array, string, number, bool, null) fails every
        // lookup below, but the object test is written out so the envelope
        // contract is legible rather than implied by serde_json's Value::get.
        let (true, Some("2.0"), Some(method)) = (
            parsed.is_object(),
            parsed.get("jsonrpc").and_then(Value::as_str),
            parsed.get("method").and_then(Value::as_str).map(str::to_owned),
        ) else {
            return FrameDisposition::Reject {
                code: INVALID_REQUEST_CODE,
                message: "Invalid Request: malformed JSON-RPC envelope".to_string(),
            };
        };
        match parsed.get("id").cloned() {
            None => FrameDisposition::Notification,
            Some(id) => FrameDisposition::Request { parsed, method, id },
        }
    }
}
