use super::*;
use crate::core::build_frame::build_frame;

/// File one Chronicle memory into the estate via `moot_file_memory`.
pub(super) fn chronicle_estate_file(
    daemon: &dyn crate::commands::harness_memory::DaemonHttp,
    port: u16,
    location: &str,
    content: &str,
    subject: &str,
    event_time: &str,
    kind: &str,
) -> Result<(), String> {
    let bytes = build_frame(1, "tools/call", &json!({
        "name": "moot_file_memory",
        "arguments": {
            "location": location,
            "content": content,
            "subject": subject,
            "event_time": event_time,
            "kind": kind,
        }
    }))
    .into_bytes();
    let (status, body) = daemon.post_frame(port, &bytes).map_err(|e| e.to_string())?;
    if status != 200 {
        let msg = String::from_utf8_lossy(&body).into_owned();
        return Err(format!("daemon returned HTTP {status}: {msg}"));
    }
    Ok(())
}
