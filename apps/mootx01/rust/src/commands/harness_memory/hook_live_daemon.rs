/// Hook-path `DaemonHttp` implementation: 2s connect + 2s read timeouts.
///
/// Use exclusively for `hook_capture` (via `hook_decide` and `capture_decision`).
/// The in-session hook MUST NOT freeze Claude Code; on any error the caller
/// falls through to the allow-through path. The serve path (LiveDaemon) keeps
/// its 3600s timeout for long lens/synthesis calls.
pub struct HookLiveDaemon;
