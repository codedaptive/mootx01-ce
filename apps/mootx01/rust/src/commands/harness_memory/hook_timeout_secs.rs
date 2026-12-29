/// Connect timeout (seconds) for the hook-path HTTP client.
///
/// The hook runs inline in Claude Code's PreToolUse dispatch. A long timeout
/// would freeze the Claude Code session while waiting for a slow or unreachable
/// daemon. The serve path (LiveDaemon via daemon_client) intentionally keeps
/// 3600s for long lens calls; hook intercepts must resolve fast or fall through
/// to the allow-through path.
pub const HOOK_CONNECT_TIMEOUT_SECS: u64 = 2;

/// Read timeout (seconds) for the hook-path HTTP client.
/// See `HOOK_CONNECT_TIMEOUT_SECS` for rationale.
pub const HOOK_READ_TIMEOUT_SECS: u64 = 2;
