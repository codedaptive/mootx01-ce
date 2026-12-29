// Installer+MergeIntoTOMLConfig.swift
//
// Merges the mootx01 MCP entry into a TOML client config (Codex, Grok CLI).

import Foundation

extension Installer {
    /// Merge the mootx01 MCP entry into a TOML config file (Codex, Grok CLI).
    ///
    /// Codex and Grok CLI store MCP servers as `[mcp_servers.<name>]` tables
    /// (`~/.codex/config.toml`, `~/.grok/config.toml`). There is no Foundation TOML codec and the kit
    /// ships zero external dependencies, so this is a deliberate line-based
    /// merge rather than a parse/re-emit round-trip: it replaces only the
    /// `[mcp_servers.<serverName>]` table (and any of its child subtables) and
    /// preserves every other line — other tables, top-level keys, comments,
    /// formatting — verbatim.
    ///
    /// The entry shape follows the same transport logic as the JSON writer:
    ///   - supportsLocalHTTP → `url = "<daemonURL>"`
    ///   - useProxyBridge    → `command = "<proxySymlinkPath>"` (bare, no args)
    ///   - direct stdio      → `command`/`args = ["serve"]`
    ///
    /// - Throws: `InstallerError.malformedConfig` if the existing file contains
    ///   a JSON object (the signature of a prior broken install that wrote JSON
    ///   into the TOML file); filesystem errors on read/write.
    public static func mergeIntoTOMLConfig(
        at configURL: URL,
        client: MCPClient,
        binaryPath: String,
        daemonURL: String,
        directStdio: Bool = false,
        vaultOff: Bool = false
    ) throws {
        let header = "[mcp_servers.\(client.serverName)]"
        var block = [header]
        if directStdio {
            block.append("command = \(Self.tomlBasicString(binaryPath))")
            block.append("args = [\"serve\"]")
            if vaultOff {
                block.append("env = { MOOTX01_HTTP_PORT = \"\", MOOTX01_VAULT = \"0\" }")
            } else {
                block.append("env = { MOOTX01_HTTP_PORT = \"\" }")
            }
        } else if client.supportsLocalHTTP {
            block.append("url = \(Self.tomlBasicString(daemonURL))")
        } else if client.useProxyBridge {
            let proxyPath = Self.proxyBinaryPath(from: binaryPath)
            block.append("command = \(Self.tomlBasicString(proxyPath))")
        } else {
            block.append("command = \(Self.tomlBasicString(binaryPath))")
            block.append("args = []")
        }
        let newTable = block.joined(separator: "\n")

        var existingText = ""
        if FileManager.default.fileExists(atPath: configURL.path) {
            let data = try Data(contentsOf: configURL).strippingLeadingUTF8BOM
            existingText = String(decoding: data, as: UTF8.self)
            // A config.toml whose content is a JSON object is the fingerprint of
            // a prior broken install (JSON written into the TOML file). Appending
            // a TOML table would leave the file invalid either way, so refuse and
            // tell the user how to recover rather than compounding the corruption.
            let trimmed = existingText.trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmed.first == "{",
               (try? JSONSerialization.jsonObject(with: Data(trimmed.utf8))) != nil {
                throw InstallerError.malformedConfig(
                    path: configURL.path,
                    detail: "file contains JSON, not TOML (likely a prior broken install). Back it up and remove it, then re-run."
                )
            }
        }

        let merged = Self.replacingTOMLTable(in: existingText, header: header, with: newTable)
        let dir = configURL.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        try Data(merged.utf8).write(to: configURL, options: .atomic)
    }
}
