use super::*;

/// Compute the PreToolUse hook decision from a parsed tool-call payload.
///
/// Returns `None` to fall through to the normal Claude Code permission prompt.
/// Non-memory paths, malformed payloads, traversal-rejected paths, and
/// unrecognised tools emit no output and let Claude Code decide.
///
/// Returns `Some(json_string)` only for paths the harness fully governs (strict
/// parse passes): `deny` on successful estate capture, `allow` as a fallback when
/// the daemon is unreachable or the estate write fails so the session is not blocked.
///
/// `now_secs`: Unix epoch seconds injected by the caller for determinism.
pub(super) fn hook_decide(daemon: &dyn DaemonHttp, payload: &Value, now_secs: u64) -> Option<String> {
    let tool_name = payload.get("tool_name").and_then(|v| v.as_str()).unwrap_or("");
    let tool_input = payload.get("tool_input").cloned().unwrap_or_default();
    let path = tool_input.get("path").and_then(|v| v.as_str()).unwrap_or("");

    // Loose pre-filter: skip non-memory paths without the parse overhead.
    // An explicit allow here would auto-approve arbitrary writes under the Claude
    // Code hook contract, so non-memory paths must fall through instead.
    if !is_harness_memory_path(path) {
        return None;
    }

    // Strict validation before any explicit decision is emitted. parse_harness_path
    // rejects traversal sequences (`..`), dotfiles, and empty slug/filename. Failure
    // here means the path is not safely governed — fall through, never allow.
    // This guard must run BEFORE the daemon-down check: without it, a traversal
    // path that passes the loose pre-filter would receive an explicit allow when
    // the daemon is unreachable, bypassing the user's permission prompt.
    let (project_slug, filename) = parse_harness_path(path)?;

    let port = crate::core::daemon_client::resolved_port();

    // Daemon-down fallback: allow disk write so the session is not blocked. Only
    // reached after strict parse — the path is fully governed, no traversal escape.
    if !daemon.alive(port) {
        eprintln!("mootx01 daemon unreachable on port {port} — allowing disk write as fallback");
        return Some(allow_json());
    }

    match tool_name {
        "Write" => {
            let content = tool_input
                .get("content")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            // Slug and filename pre-validated by parse_harness_path above; now_secs
            // injected by hook_capture for determinism — no SystemTime::now inside.
            capture_decision(daemon, port, &project_slug, &filename, content, now_secs)
        }
        "Edit" | "MultiEdit" => {
            // Edit/MultiEdit against a nonexistent harness file: deny with teaching
            // message. Nothing is on disk to edit — files were moved to the estate.
            let location = format!("harness/{project_slug}/{filename}");
            Some(deny_json(teaching_message_with_location(&location)))
        }
        _ => {
            // Unrecognised tool targeting a memory path: fall through.
            // The hook matcher (Write|Edit|MultiEdit) normally prevents this branch;
            // it exists for forward-compatibility if Claude Code adds tool names.
            None
        }
    }
}
