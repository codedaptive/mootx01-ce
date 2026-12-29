use super::*;

/// Dispatch `mootx01 hook-capture`.
///
/// Reads the Claude Code PreToolUse stdin JSON, intercepts writes to the
/// project-memory path, posts the content to the estate, then outputs the
/// allow/deny JSON to stdout.  Called by the capture hook script installed
/// at `~/.mootx01/hooks/capture-harness-memory.sh`.
///
/// Uses `HookLiveDaemon` (2s connect + 2s read) rather than `LiveDaemon`
/// (3600s read) — the hook MUST NOT freeze Claude Code when the daemon is
/// slow or unreachable. On any timeout the allow-through fallback fires.
pub fn run_hook_capture() -> ExitCode {
    harness_memory::hook_capture(&harness_memory::HookLiveDaemon);
    ExitCode::SUCCESS
}
