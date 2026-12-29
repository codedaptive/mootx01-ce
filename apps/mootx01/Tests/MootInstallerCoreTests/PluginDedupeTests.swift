// PluginDedupeTests.swift
//
// MCP connection ownership and install-moment dedupe.
// Covers PluginDetector.isPluginInstalled/isPluginEnabled/ownsConnection,
// ownsConnection(clientID:) and pluginOwnedClients (per-client registry dispatch),
// MCPEntryClassifier.classify (including its positive shape check), and Installer.dedupeDirectEntry/uninstall's ownership-aware removal —
// the four-state matrix (plugin present/absent × prior direct entry
// present/absent) plus the "non-default entry survives untouched" guarantee
// and the installed-but-disabled-plugin guarantee.
// This file holds the suite, its plugin ID and its fixture helpers; the
// tests are in PluginDedupeTests+*.swift.
//
// SAFETY: every test uses an injected sandbox home directory
// (makeSandboxHome here, cleanupSandbox in cleanupSandbox.swift; same pattern as InstallerTests). Never
// point PluginDetector or Installer at the real ~/.claude, ~/.claude.json,
// or ~/.claude/settings.json.

import Testing
import Foundation
@testable import MootInstallerCore

@Suite("Plugin dedupe")
struct PluginDedupeTests {

    let pluginID = "mootx01@mootx01"

    // MARK: - Helpers

    /// Writes the Codex enablement record: `[plugins."mootx01@mootx01"]` with
    /// `enabled = true` in `~/.codex/config.toml`, the shape
    /// `PluginDetector.isCodexPluginEnabled` reads.
    func writeCodexConfigEnabled(home: URL) throws {
        let path = home.appendingPathComponent(".codex/config.toml")
        try FileManager.default.createDirectory(at: path.deletingLastPathComponent(), withIntermediateDirectories: true)
        try "[plugins.\"\(pluginID)\"]\nenabled = true\n".write(to: path, atomically: true, encoding: .utf8)
    }

    /// Writes `~/.codex/config.toml` with `text` exactly as given, so a test can
    /// choose the line endings (CRLF fixtures are built with explicit "\r\n").
    func writeCodexConfig(home: URL, text: String) throws {
        let path = home.appendingPathComponent(".codex/config.toml")
        try FileManager.default.createDirectory(at: path.deletingLastPathComponent(), withIntermediateDirectories: true)
        try text.write(to: path, atomically: true, encoding: .utf8)
    }

    /// Writes a versioned Codex package manifest at
    /// `~/.codex/plugins/cache/mootx01/mootx01/<version>/.codex-plugin/plugin.json`,
    /// the cache layout `PluginDetector.codexInstalledVersion` scans.
    func writeCodexCacheManifest(home: URL, version: String) throws {
        let manifest = home.appendingPathComponent(
            ".codex/plugins/cache/mootx01/mootx01/\(version)/.codex-plugin/plugin.json")
        try FileManager.default.createDirectory(at: manifest.deletingLastPathComponent(), withIntermediateDirectories: true)
        try #"{"name":"mootx01","version":"\#(version)"}"#.write(to: manifest, atomically: true, encoding: .utf8)
    }

    func writeInstalledPlugins(home: URL, plugins: [String]) throws {
        let path = home.appendingPathComponent(".claude/plugins/installed_plugins.json")
        try FileManager.default.createDirectory(at: path.deletingLastPathComponent(), withIntermediateDirectories: true)
        var pluginsObj: [String: Any] = [:]
        for id in plugins {
            pluginsObj[id] = [[
                "scope": "user",
                "installPath": "/Users/test/.claude/plugins/cache/mootx01/mootx01/1.0.15",
                "version": "1.0.15",
            ]]
        }
        let root: [String: Any] = ["version": 2, "plugins": pluginsObj]
        try JSONSerialization.data(withJSONObject: root).write(to: path)
    }

    /// Writes raw `json` text to `~/.claude/settings.json` in the sandbox —
    /// used to control `enabledPlugins` state. Accepts arbitrary
    /// (including deliberately malformed) text so tests can exercise the
    /// fail-closed decode path.
    func writeSettings(home: URL, json: String) throws {
        let path = home.appendingPathComponent(".claude/settings.json")
        try FileManager.default.createDirectory(at: path.deletingLastPathComponent(), withIntermediateDirectories: true)
        try json.write(to: path, atomically: true, encoding: .utf8)
    }

    func directEntry(client: MCPClient, home: URL) throws -> [String: Any]? {
        let configURL = home.appendingPathComponent(client.configPath)
        guard FileManager.default.fileExists(atPath: configURL.path) else { return nil }
        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: configURL)) as? [String: Any]
        let servers = obj?[client.jsonServersKey] as? [String: Any]
        return servers?[client.serverName] as? [String: Any]
    }

    func makeSandboxHome() throws -> URL {
        let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("plugin-dedupe-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp
    }
}
