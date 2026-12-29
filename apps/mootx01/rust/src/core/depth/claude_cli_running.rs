//! `ClaudeCliRunning`, the seam over invoking the `claude` CLI.

/// Abstraction over invoking the `claude` CLI (plugin-owned MCP connections:
/// "stranded cache"). The two ports keep this type in sync by hand. Real callers use
/// `ProcessClaudeCliRunner`, which shells
/// out to `claude` (resolved via PATH, cross-platform); tests inject a fake
/// so the refresh path is unit-testable without touching a real Claude Code
/// installation. Absence of the CLI on PATH and a nonzero exit both surface
/// as `false` — the caller never fails the install over this, only prints a
/// fallback instruction.
pub trait ClaudeCliRunning {
    /// Runs `claude <args>`. Returns `true` on a clean (exit 0) run, `false`
    /// if `claude` is absent from PATH or exits nonzero.
    fn run(&self, args: &[&str]) -> bool;
}
