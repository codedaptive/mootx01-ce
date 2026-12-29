use super::*;

/// `mootx01 hook-capture` — Claude Code PreToolUse hook entry point.
///
/// Reads the tool-call JSON from stdin. For writes targeting the harness memory
/// path, posts the content to the estate and outputs a deny decision with a
/// teaching message. Non-memory paths, malformed input, and traversal-rejected
/// paths emit NO output — Claude Code falls through to its normal permission
/// prompt.
///
/// Daemon-down fallback: ALLOW on governed paths (losing a memory is worse than
/// a stray file; the next ingest sweep recovers stragglers).
///
/// Claude Code reads stdout for the permission decision:
///   deny  → `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"<msg>"}}`
///   allow → `{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"allow"}}`
///   (no output) → fall-through to normal permission handling
pub fn hook_capture(daemon: &dyn DaemonHttp) {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).ok();

    let payload: Value = match serde_json::from_str(&input) {
        Ok(v) => v,
        // Malformed input: emit nothing — fall-through to Claude Code default.
        Err(_) => return,
    };

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    if let Some(decision) = hook_decide(daemon, &payload, now_secs) {
        println!("{decision}");
    }
    // None: emit nothing — Claude Code falls through to normal permission handling.
}
