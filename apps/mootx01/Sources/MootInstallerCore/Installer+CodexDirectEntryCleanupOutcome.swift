// Installer+CodexDirectEntryCleanupOutcome.swift
//
// The outcome of `cleanupRedundantCodexDirectEntry`.

import Foundation

extension Installer {
    /// Outcome of `cleanupRedundantCodexDirectEntry`. Every leave-alone path
    /// is distinguished so the upgrade CLI can print an accurate line per case.
    public enum CodexDirectEntryCleanupOutcome: Equatable, Sendable {
        /// The Codex plugin does not own the MCP connection (not installed,
        /// or not enabled) — nothing to reconcile; any direct entry is the
        /// client's working wiring and is left untouched.
        case pluginNotOwner
        /// No config file, or no `[mcp_servers.mootx01]` table in it.
        case notPresent
        /// The entry is present but NOT confirmed to be the installer's own
        /// default-database wiring: `MCPEntryClassifier` returned `.foreign`,
        /// or the table could not be parsed for classification. Left
        /// untouched; `reason` names why, for the printed report.
        case retainedForeign(reason: String)
        /// Backup or removal failed. Fail-closed: no removal ever happens
        /// without a completed backup, so the config still carries the entry.
        case failed(message: String)
        /// The entry was confirmed `.oursDefault`, backed up, and removed.
        case removed
    }
}
