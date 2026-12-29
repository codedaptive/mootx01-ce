// PluginDetector+Codex.swift
//
// MCP connection ownership: Codex plugin detection. Overview: MCPEntryOwnership.swift.

import Foundation

extension PluginDetector {

    /// Codex keeps plugin enablement in config.toml and materializes marketplace
    /// packages under ~/.codex/plugins/cache/<marketplace>/<name>/<version>.
    /// Both signals are required before the installer lets the plugin own MCP.
    public static func isCodexPluginEnabled(pluginID: String, homeDirectory: URL) -> Bool {
        let config = homeDirectory.appendingPathComponent(".codex/config.toml")
        guard let text = try? String(contentsOf: config, encoding: .utf8) else { return false }
        let acceptedHeaders = ["[plugins.\"\(pluginID)\"]", "[plugins.'\(pluginID)']"]
        var inTable = false
        for line in text.components(separatedBy: "\n") {
            // CRLF configs leave a trailing \r after splitting on \n.
            let trimmed = line.trimmingCharacters(in: .whitespacesAndNewlines)
            if trimmed.hasPrefix("[") && trimmed.hasSuffix("]") {
                inTable = acceptedHeaders.contains(trimmed)
                continue
            }
            guard inTable, !trimmed.hasPrefix("#"), let equal = trimmed.firstIndex(of: "=") else { continue }
            let key = trimmed[..<equal].trimmingCharacters(in: .whitespacesAndNewlines)
            let value = trimmed[trimmed.index(after: equal)...].trimmingCharacters(in: .whitespacesAndNewlines)
            if key == "enabled" { return value == "true" }
        }
        return false
    }

    /// Returns the version of the newest cached Codex package for `pluginID`
    /// under `~/.codex/plugins/cache/<marketplace>/<name>/<version>`, read from
    /// the package's native or Claude-only manifest, or `nil` when no versioned
    /// manifest is cached. Presence of a manifest, not `config.toml`, is what
    /// proves the package was materialized; pair with `isCodexPluginEnabled`.
    public static func codexInstalledVersion(
        pluginID: String = "mootx01@mootx01", homeDirectory: URL
    ) -> String? {
        let parts = pluginID.split(separator: "@", maxSplits: 1).map(String.init)
        guard parts.count == 2 else { return nil }
        let root = homeDirectory
            .appendingPathComponent(".codex/plugins/cache", isDirectory: true)
            .appendingPathComponent(parts[1], isDirectory: true)
            .appendingPathComponent(parts[0], isDirectory: true)
        guard let versions = try? FileManager.default.contentsOfDirectory(
            at: root, includingPropertiesForKeys: [.isDirectoryKey],
            options: [.skipsHiddenFiles]) else { return nil }
        return versions.compactMap { directory -> String? in
            // Codex can install a shared marketplace whose source exposes only
            // the Claude discovery manifest. Prefer the native Codex manifest,
            // but also recognize a Claude-only package so upgrade-time ownership
            // dedupe can converge it safely.
            for relative in [".codex-plugin/plugin.json", ".claude-plugin/plugin.json"] {
                let manifest = directory.appendingPathComponent(relative)
                guard let data = try? Data(contentsOf: manifest),
                      let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
                else { continue }
                if let version = object["version"] as? String { return version }
            }
            return nil
        }.sorted(by: versionGreaterThan).first
    }

    /// True when the Codex plugin `pluginID` both is enabled in `config.toml`
    /// and has a cached versioned package manifest. Either signal alone is not
    /// enough: an enabled config with no cached package owns no connection.
    public static func ownsCodexConnection(
        pluginID: String, homeDirectory: URL
    ) -> Bool {
        isCodexPluginEnabled(pluginID: pluginID, homeDirectory: homeDirectory)
            && codexInstalledVersion(pluginID: pluginID, homeDirectory: homeDirectory) != nil
    }

    private static func versionGreaterThan(_ a: String, _ b: String) -> Bool {
        func parts(_ value: String) -> [Int] {
            value.split(separator: ".").map {
                Int($0.prefix(while: \.isNumber)) ?? 0
            }
        }
        let lhs = parts(a), rhs = parts(b)
        for index in 0..<max(lhs.count, rhs.count) {
            let l = index < lhs.count ? lhs[index] : 0
            let r = index < rhs.count ? rhs[index] : 0
            if l != r { return l > r }
        }
        return a > b
    }
}
