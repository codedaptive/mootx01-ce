// UpgradeReconciliationTests.swift
//
// Regression coverage: upgrade-time reconciliation must respect
// ownership and recorded user intent.
//
// `Installer.cleanupRedundantCodexDirectEntry` removes the
// direct `[mcp_servers.mootx01]` entry from ~/.codex/config.toml ONLY when
// the plugin owns the connection AND the entry classifies `.oursDefault`
// via MCPEntryClassifier. Entries the installer does not own (foreign
// shape) or that are scoped elsewhere (env override, `--db` args,
// non-default-port URL, unparseable table) survive untouched.
//
// `DepthInstaller.apply(depth: .plugin,
// preserveRecordedPluginDisable: true)` (the upgrade posture) preserves an
// EXPLICIT `enabledPlugins["mootx01@mootx01"] = false` recorded in
// ~/.claude/settings.json, while an absent entry still enables (no
// recorded decision), and the install posture (default parameter) keeps
// the enable-on-register behavior.
//
// This file holds the suite, its plugin ID and its shared fixtures; the
// tests are in UpgradeReconciliationTests+*.swift.
//
// SAFETY: every test uses an injected sandbox home directory
// (makeSandboxHome/cleanupSandbox, same pattern as PluginDedupeTests).
// Never point these APIs at the real ~/.claude or ~/.codex.

import Testing
import Foundation
@testable import MootInstallerCore

@Suite("Upgrade reconciliation — ownership and recorded intent")
struct UpgradeReconciliationTests {

    let pluginID = "mootx01@mootx01"

    // MARK: - Fixtures

    /// Writes a Codex config carrying an enabled plugin registration plus
    /// `table` (the `[mcp_servers.mootx01]` variant under test), and the
    /// plugin cache directory — together satisfying
    /// `PluginDetector.ownsCodexConnection`.
    func makeCodexPluginOwner(home: URL, table: String) throws {
        try writeCodexConfig(home: home, text: """
            [plugins."mootx01@mootx01"]
            enabled = true

            \(table)
            """)
        try writeCodexPluginCache(home: home)
    }

    func writeCodexConfig(home: URL, text: String) throws {
        let url = home.appendingPathComponent(".codex/config.toml")
        try FileManager.default.createDirectory(
            at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try text.write(to: url, atomically: true, encoding: .utf8)
    }

    func writeCodexPluginCache(home: URL) throws {
        let manifestDir = home.appendingPathComponent(
            ".codex/plugins/cache/mootx01/mootx01/1.0.15/.codex-plugin", isDirectory: true)
        try FileManager.default.createDirectory(
            at: manifestDir, withIntermediateDirectories: true)
        try #"{"name":"mootx01","version":"1.0.15"}"#.write(
            to: manifestDir.appendingPathComponent("plugin.json"),
            atomically: true, encoding: .utf8)
    }

    func codexConfigText(home: URL) throws -> String {
        try String(contentsOf: home.appendingPathComponent(".codex/config.toml"),
                   encoding: .utf8)
    }

    func makeSandboxHome() throws -> URL {
        let tmp = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent("upgrade-reconciliation-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        return tmp
    }
}
