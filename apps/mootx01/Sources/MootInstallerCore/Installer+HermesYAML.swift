// Installer+HermesYAML.swift
//
// Merges and removes the mootx01 entry in Hermes' shared `config.yaml`.

import Foundation

extension Installer {
    /// Merge the mootx01 entry into Hermes' shared `config.yaml`. Schema
    /// verified against the real hermes-agent `cli-config.yaml.example`:
    /// a top-level `mcp_servers:` mapping whose HTTP entries carry a `url:`
    /// key. Line-based, same discipline as the TOML merge: only our own
    /// block is touched, every other line preserved verbatim. Flow style
    /// (`mcp_servers: {…}`) is refused rather than risked.
    ///
    /// When `url` is non-nil the entry is written as a URL entry
    /// (`url: <url>`). When `url` is nil a command entry is written
    /// (`command: <binaryPath>\nargs: ["serve"]`) to avoid a fixed
    /// unauthenticated loopback address.
    public static func mergeIntoHermesYAML(
        at configURL: URL,
        serverName: String,
        binaryPath: String,
        url: String?,
        vaultOff: Bool = false
    ) throws {
        let existing: String
        if FileManager.default.fileExists(atPath: configURL.path) {
            let data = try Data(contentsOf: configURL).strippingLeadingUTF8BOM
            existing = String(decoding: data, as: UTF8.self)
            let trimmed = existing.trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmed.hasPrefix("{"),
               (try? JSONSerialization.jsonObject(with: Data(trimmed.utf8))) != nil {
                throw InstallerError.malformedConfig(
                    path: configURL.path,
                    detail: "file contains JSON, not YAML (likely a prior broken install). Restore from the .bak- backup beside it or remove it, then re-run."
                )
            }
        } else {
            existing = ""
        }
        var block: String
        if let url {
            block = "  \(serverName):\n    url: \(url)"
        } else {
            block = "  \(serverName):\n    command: \(binaryPath)\n    args: [\"serve\"]"
            block += "\n    env:\n      MOOTX01_HTTP_PORT: \"\""
            if vaultOff {
                block += "\n      MOOTX01_VAULT: \"0\""
            }
        }
        let merged = try replacingHermesBlock(
            in: existing,
            serverName: serverName,
            replacement: block,
            path: configURL.path
        )
        let dir = configURL.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        try merged.write(to: configURL, atomically: true, encoding: .utf8)
    }

    /// Remove the mootx01 block from Hermes' `config.yaml`. Absent file or
    /// absent entry is a no-op. When the removal leaves `mcp_servers:` with
    /// no children at all (the section we created on install), the bare
    /// section line and its preceding blank separator are dropped too, so
    /// install → uninstall restores the original file byte-identically.
    public static func removeFromHermesYAML(at configURL: URL, serverName: String) throws {
        guard FileManager.default.fileExists(atPath: configURL.path) else { return }
        let existing = try String(contentsOf: configURL, encoding: .utf8)
        let entryHeader = "  \(serverName):"
        let present = existing.components(separatedBy: "\n").contains {
            $0.hasSuffix(" ") ? String($0.reversed().drop(while: { $0 == " " }).reversed()) == entryHeader
                              : $0 == entryHeader
        }
        guard present else { return }
        let stripped = try replacingHermesBlock(
            in: existing,
            serverName: serverName,
            replacement: nil,
            path: configURL.path
        )
        let final = droppingEmptyHermesSection(stripped)
        try final.write(to: configURL, atomically: true, encoding: .utf8)
    }
}
