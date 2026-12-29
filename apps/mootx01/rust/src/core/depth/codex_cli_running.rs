//! `CodexCliRunning`, the seam over invoking the `codex` CLI.

/// Codex CLI seam. Tests use a fake; production runs without terminal input and
/// with a deadline. `None` means unavailable, unsuccessful, or malformed output.
pub trait CodexCliRunning {
    fn run(&self, args: &[&str]) -> Option<String>;
}
