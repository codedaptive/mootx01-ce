use super::*;

/// File one memory entry to the estate via `moot_file_memory`.
///
/// - `location`: estate location hint, e.g. `harness-import/<slug>/<name>`.
///   No `/memories/` prefix — the ARIA tool accepts the bare location.
/// - `content`: verbatim file body (byte-exact for restore round-trips)
/// - `subject`: one-line telegraphic assertion (≤120 chars) for recall result
///   lists. Required by the estate.
/// - `event_time`: ISO 8601 UTC string (typically the source file's mtime)
/// - `kind`: `"list"` for MEMORY.md index files, `"prose"` otherwise
pub(super) fn estate_file(
    daemon: &dyn DaemonHttp,
    port: u16,
    location: &str,
    content: &str,
    subject: &str,
    event_time: &str,
    kind: &str,
) -> Result<(), String> {
    // Emit point for the harness_memory.ingest.filed metric.
    call_tool(daemon, port, "moot_file_memory", json!({
        "location": location,
        "content": content,
        "subject": subject,
        "event_time": event_time,
        "kind": kind,
    }))
    .map_err(|e| e.to_string())?;
    Ok(())
}
