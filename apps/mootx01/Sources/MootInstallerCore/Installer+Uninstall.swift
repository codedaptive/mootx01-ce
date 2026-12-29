// Installer+Uninstall.swift
//
// Removes the mootx01 MCP server entry from one client's config file.

import Foundation

extension Installer {
    /// Remove the mootx01 MCP server entry from a client's config file.
    ///
    /// - Parameters:
    ///   - client: the client to unconfigure.
    ///   - homeDirectory: user's home directory.
    ///   - workingDirectory: CWD at uninstall time.
    ///   - local: when true and client is Claude Code, target `.mcp.json`.
    /// - Returns: the outcome. JSON-format clients are
    ///   ownership-aware: a `.foreign` entry (env override — e.g. a
    ///   development rig) is reported and left untouched rather than
    ///   removed. Other formats (TOML, Continue/Hermes YAML) remove
    ///   unconditionally: they carry no ownership check. The ownership
    ///   rules for JSON entries are in MCPEntryOwnership.swift.
    /// - Throws: filesystem or JSON errors.
    @discardableResult
    public static func uninstall(
        client: MCPClient,
        homeDirectory: URL,
        workingDirectory: URL,
        local: Bool
    ) throws -> UninstallOutcome {
        let configURL = resolveConfigURL(
            client: client,
            homeDirectory: homeDirectory,
            workingDirectory: workingDirectory,
            local: local
        )

        guard FileManager.default.fileExists(atPath: configURL.path) else { return .notPresent }

        if client.id == "continue" {
            // §4.2: timestamped backup before modification — the per-server
            // file is deleted outright; the backup preserves it.
            try backupExisting(at: configURL)
            try? FileManager.default.removeItem(at: configURL)
            return .removed
        }

        switch configURL.pathExtension.lowercased() {
        case "toml":
            // Codex config.toml. The JSON remover cannot parse TOML, so this
            // removes the server's table directly. It carries no ownership check.
            try backupExisting(at: configURL)
            try removeFromTOMLConfig(at: configURL, serverName: client.serverName)
            return .removed
        case "json", "jsonc":
            return try uninstallJSON(
                configURL: configURL,
                serversKey: client.jsonServersKey,
                serverName: client.serverName
            )
        default:
            if client.id == "hermes" {
                try backupExisting(at: configURL)
                try removeFromHermesYAML(at: configURL, serverName: client.serverName)
                return .removed
            }
            // Unknown formats: nothing was ever written by us; leave alone.
            return .notPresent
        }
    }

    /// Ownership-aware JSON removal. A `.foreign` entry (env
    /// override — e.g. a development rig pointed at a non-default data dir
    /// or estate) is reported and left untouched; only a `.oursDefault`
    /// entry is actually removed from the file. Absent file content, absent
    /// entry, or an unparseable file all resolve to `.notPresent` — there
    /// was nothing this installer could safely act on.
    static func uninstallJSON(
        configURL: URL, serversKey: String, serverName: String
    ) throws -> UninstallOutcome {
        let data = try Data(contentsOf: configURL).strippingLeadingUTF8BOM
        guard var root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            return .notPresent
        }
        var mcpServers = root[serversKey] as? [String: Any] ?? [:]
        guard let entry = mcpServers[serverName] as? [String: Any] else {
            return .notPresent
        }
        if case let .foreign(reason) = MCPEntryClassifier.classify(entry: entry) {
            return .retainedForeign(reason: reason, path: configURL.path)
        }

        // §4.2: timestamped backup immediately before the write that actually
        // modifies the file — not taken for entries left untouched above.
        try backupExisting(at: configURL)

        mcpServers.removeValue(forKey: serverName)
        if mcpServers.isEmpty {
            root.removeValue(forKey: serversKey)
        } else {
            root[serversKey] = mcpServers
        }
        let updated = try JSONSerialization.data(
            withJSONObject: root,
            options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        )
        try updated.write(to: configURL, options: .atomic)
        return .removed
    }
}
