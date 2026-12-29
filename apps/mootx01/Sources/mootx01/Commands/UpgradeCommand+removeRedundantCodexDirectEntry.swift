// UpgradeCommand+removeRedundantCodexDirectEntry.swift
//
// The Codex config step that removes the redundant direct MCP entry.

import Foundation
import MootInstallerCore

extension UpgradeCommand {
    /// Remove the redundant direct `[mcp_servers.mootx01]` entry from
    /// `~/.codex/config.toml` when the MOOT Codex plugin owns the MCP
    /// connection. Both the plugin and the direct installer use the same
    /// `"mootx01"` server key, so a user who had both wired ends up with two
    /// connections to the same estate. This step collapses them to one —
    /// but ONLY when the entry is confirmed to be the installer's own
    /// default-database wiring.
    ///
    /// The guard, ownership classification, backup, and removal all live in
    /// `Installer.cleanupRedundantCodexDirectEntry` (MootInstallerCore, where
    /// they are unit-testable): the plugin must own the connection, AND the
    /// entry must classify `.oursDefault` via `MCPEntryClassifier` — an
    /// entry scoped elsewhere (env override, `--db` estate override,
    /// non-default-port URL) or not shaped like ours is reported here and
    /// left untouched. This wrapper only prints the outcome.
    func removeRedundantCodexDirectEntry(home: URL) {
        switch Installer.cleanupRedundantCodexDirectEntry(homeDirectory: home) {
        case .pluginNotOwner, .notPresent:
            // Nothing to reconcile — idempotent silence, matching the other
            // convergence steps' no-op posture.
            break
        case let .retainedForeign(reason):
            print("""
                  \u{24D8} Codex config: [mcp_servers.mootx01] in ~/.codex/config.toml \
                left untouched — \(reason).
                """)
        case let .failed(message):
            print("  \u{2717} \(message)")
        case .removed:
            print("  \u{2713} Removed redundant direct MCP entry from Codex config (plugin owns connection).")
        }
    }
}
