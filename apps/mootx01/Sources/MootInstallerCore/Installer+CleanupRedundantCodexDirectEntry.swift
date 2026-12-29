// Installer+CleanupRedundantCodexDirectEntry.swift
//
// Upgrade-time removal of the redundant Codex direct entry, ownership-gated.

import Foundation

extension Installer {
    /// Remove the redundant direct `[mcp_servers.mootx01]` entry from
    /// `~/.codex/config.toml` when the MOOT Codex plugin owns the MCP
    /// connection — but ONLY when the entry is confirmed to be the
    /// installer's own default-database wiring.
    ///
    /// Ownership gate: the entry is extracted from the TOML table and run
    /// through `MCPEntryClassifier.classify(entry:)` — the same shared
    /// classification the install-time dedupe (`dedupeDirectEntry`) and the
    /// JSON uninstall path use. An entry that classifies `.foreign` (an
    /// `args` `--db` estate selection, a non-default-port URL, or a shape
    /// that does not resolve to the mootx01 binary or the loopback daemon
    /// endpoint) is reported and left untouched: a stale redundant entry is
    /// a far smaller harm than silently deleting a user's scoped working
    /// configuration. A table that cannot be parsed confidently is treated
    /// exactly the same way — classification failure NEVER enables removal.
    ///
    /// Backup discipline: fail-closed. The file is copied to
    /// `config.toml.mootx01-backup` before modification; a backup failure
    /// aborts the cleanup with the config untouched.
    ///
    /// Lives in MootInstallerCore (rather than as UpgradeCommand private
    /// logic) so the ownership gate is directly unit-testable from
    /// `MootInstallerCoreTests` with an injected sandbox home — the same
    /// extraction rationale as `DepthInstaller.hostsWithExistingPluginDirectory`.
    public static func cleanupRedundantCodexDirectEntry(
        pluginID: String = "mootx01@mootx01",
        homeDirectory: URL
    ) -> CodexDirectEntryCleanupOutcome {
        guard PluginDetector.ownsCodexConnection(
            pluginID: pluginID, homeDirectory: homeDirectory
        ) else {
            return .pluginNotOwner
        }
        let configURL = homeDirectory.appendingPathComponent(".codex/config.toml")
        guard FileManager.default.fileExists(atPath: configURL.path),
              let text = try? String(contentsOf: configURL, encoding: .utf8) else {
            return .notPresent
        }
        let header = "[mcp_servers.\(MCPClients.serverName)]"
        // CRLF is one Swift Character: split on the LF substring and trim its CR
        // for header comparison, matching Rust without normalizing the file.
        guard text.components(separatedBy: "\n").contains(where: {
            $0.trimmingCharacters(in: .whitespacesAndNewlines) == header
        }) else { return .notPresent }

        // Ownership classification BEFORE any write. nil means the table
        // exists but could not be parsed with confidence — retain, never
        // remove what we cannot positively identify as ours.
        guard let entry = tomlServerEntry(in: text, serverName: MCPClients.serverName) else {
            return .retainedForeign(
                reason: "entry could not be parsed for ownership classification")
        }
        if case let .foreign(reason) = MCPEntryClassifier.classify(entry: entry) {
            return .retainedForeign(reason: reason)
        }

        // Backup before modification, fail-closed on error.
        let backupURL = configURL.deletingLastPathComponent()
            .appendingPathComponent("config.toml.mootx01-backup")
        do {
            if FileManager.default.fileExists(atPath: backupURL.path) {
                try FileManager.default.removeItem(at: backupURL)
            }
            try FileManager.default.copyItem(at: configURL, to: backupURL)
        } catch {
            return .failed(message: "could not back up Codex config: \(error)")
        }
        do {
            try removeFromTOMLConfig(at: configURL, serverName: MCPClients.serverName)
        } catch {
            return .failed(message: "could not clean up Codex config: \(error)")
        }
        return .removed
    }
}
