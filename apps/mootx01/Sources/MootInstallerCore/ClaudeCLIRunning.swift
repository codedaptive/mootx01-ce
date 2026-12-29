// ClaudeCLIRunning.swift
//
// The seam over invoking the `claude` CLI.

import Foundation

/// Abstraction over invoking the `claude` CLI (plugin-owned MCP connections:
/// "stranded cache"). Real callers use `ProcessClaudeCLIRunner`, which shells
/// out to `claude` resolved from PATH; tests inject a fake so the refresh
/// path is unit-testable without touching a real Claude Code installation.
/// Absence of the CLI on PATH and a nonzero exit both surface as `false` —
/// the caller never fails the install over this, only prints a fallback
/// instruction.
public protocol ClaudeCLIRunning: Sendable {
    /// Runs `claude <arguments>`. Returns `true` on a clean (exit 0) run,
    /// `false` if `claude` is absent from PATH or exits nonzero.
    func run(arguments: [String]) -> Bool
}
