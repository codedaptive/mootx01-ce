use serde_json::Value;

use crate::core::daemon_client;

use super::Transport;

pub(super) fn http_transport(port: u16, endpoint: String) -> Transport {
    Transport {
        kind: "http".to_string(),
        endpoint: Some(endpoint),
        send: Box::new(move |frame: &[u8], expect_id: Option<&Value>| {
            let (status, body) = daemon_client::post_frame(port, frame)
                .map_err(|e| format!("daemon request failed: {e}"))?;

            // Notification: return Ok(None) BEFORE any status check.
            // The daemon acks notifications with 202 empty body; there is no
            // response frame to parse. Checking status for a notification is
            // meaningless — the caller does not wait for a response object.
            if expect_id.is_none() {
                return Ok(None);
            }

            if !(200..=299).contains(&status) {
                return Err(format!("daemon returned HTTP {status}"));
            }

            // Long tool calls are legitimate: lens/synthesis on a large estate
            // legitimately runs for minutes. daemon_client::post_frame carries a
            // 3600 s read timeout — the cloud agent owns its own timeout policy;
            // this hop must not impose a shorter one.
            let v: Value = serde_json::from_slice(&body)
                .map_err(|_| "daemon returned non-JSON response".to_string())?;
            if !v.is_object() {
                return Err("daemon returned non-JSON response".to_string());
            }
            Ok(Some(v))
        }),
    }
}
