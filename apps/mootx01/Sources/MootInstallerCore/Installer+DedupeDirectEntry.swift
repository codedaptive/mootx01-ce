// Installer+DedupeDirectEntry.swift
//
// Install-time dedupe of a direct entry when a plugin owns the connection.

import Foundation

extension Installer {
    /// Install-time dedupe: when `client`'s plugin already owns the MCP connection
    /// (detected by the caller via `PluginDetector`), the CLI installer must
    /// skip writing a competing direct entry AND clean up any direct entry a
    /// PRIOR install wrote — but only when that entry is confirmed
    /// `.oursDefault` (§4). A `.foreign` entry (env override, e.g. a
    /// development rig) is reported and left untouched. Callers still place
    /// the binary/PATH/daemon as normal — the plugin requires the binary —
    /// this only governs the direct client config entry.
    ///
    /// Scoped to JSON-format configs. Other formats, including Codex's TOML,
    /// return `.none`; `cleanupRedundantCodexDirectEntry` handles Codex's
    /// direct entry during plugin registration.
    ///
    /// - Parameters:
    ///   - client: the client whose direct entry to check (typically Claude Code).
    ///   - homeDirectory: user's home directory. Inject in tests.
    ///   - workingDirectory: CWD at install time (for --local Claude Code).
    ///   - local: when true and client is Claude Code, target `.mcp.json`.
    /// - Returns: `.none` (nothing to do), `.removedOursDefault` (cleaned
    ///   up), or `.retainedForeign` (reported, left untouched).
    /// - Throws: filesystem or JSON errors.
    @discardableResult
    public static func dedupeDirectEntry(
        client: MCPClient,
        homeDirectory: URL,
        workingDirectory: URL,
        local: Bool
    ) throws -> DirectEntryDedupeOutcome {
        let configURL = resolveConfigURL(
            client: client,
            homeDirectory: homeDirectory,
            workingDirectory: workingDirectory,
            local: local
        )
        guard FileManager.default.fileExists(atPath: configURL.path) else { return .none }
        let ext = configURL.pathExtension.lowercased()
        guard ext == "json" || ext == "jsonc" else { return .none }

        switch try uninstallJSON(
            configURL: configURL,
            serversKey: client.jsonServersKey,
            serverName: client.serverName
        ) {
        case .notPresent:
            return .none
        case .removed:
            return .removedOursDefault
        case let .retainedForeign(reason, path):
            return .retainedForeign(reason: reason, path: path)
        }
    }
}
