use super::*;

/// Capture a Write's content to the estate and return the hook decision.
///
/// `project_slug` and `filename` are pre-validated by `hook_decide` via
/// `parse_harness_path` — traversal and dotfile checks already ran before
/// this call, so no path security checks are repeated here.
///
/// Returns `Some(deny json)` on successful estate capture.
/// Returns `Some(allow json)` when the estate write fails (daemon reachable but
/// write errored) — fallback so the session is not blocked.
///
/// `now_secs` is passed from `hook_decide` for determinism — no
/// `SystemTime::now` inside this function.
pub(super) fn capture_decision(
    daemon: &dyn DaemonHttp,
    port: u16,
    project_slug: &str,
    filename: &str,
    content: &str,
    now_secs: u64,
) -> Option<String> {
    let location = format!("harness/{project_slug}/{filename}");
    let event_time = unix_secs_to_iso8601(now_secs);
    let kind = memory_kind(filename);
    let subject = extract_subject(content, filename);

    match estate_file(daemon, port, &location, content, &subject, &event_time, kind) {
        Ok(()) => {
            // Emit point for the harness_memory.capture.ok metric.
            Some(deny_json(teaching_message_with_location(&location)))
        }
        Err(e) => {
            // Estate capture failed — allow disk write (fallback).
            // Emit point for the harness_memory.capture.fallback metric.
            eprintln!("mootx01 estate capture failed ({e}) — allowing disk write as fallback");
            Some(allow_json())
        }
    }
}
