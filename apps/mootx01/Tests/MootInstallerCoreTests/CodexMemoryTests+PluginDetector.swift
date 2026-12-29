// CodexMemoryTests+PluginDetector.swift
//
// PluginDetector: Codex plugin ownership detection.
// Part of the Codex memory tests; the suite is declared in CodexMemoryTests.swift.

import Foundation
import Testing
@testable import MootInstallerCore

extension CodexMemoryTests {

    @Test("Codex plugin ownership requires enabled config and cached manifest")
    func codexPluginDetector() throws {
        let home = try sandbox()
        defer { try? FileManager.default.removeItem(at: home) }
        let config = home.appendingPathComponent(".codex/config.toml")
        try FileManager.default.createDirectory(at: config.deletingLastPathComponent(), withIntermediateDirectories: true)
        try "[plugins.\"mootx01@mootx01\"]\nenabled = true\n".write(
            to: config, atomically: true, encoding: .utf8)
        #expect(PluginDetector.isCodexPluginEnabled(pluginID: "mootx01@mootx01", homeDirectory: home))
        #expect(!PluginDetector.ownsCodexConnection(pluginID: "mootx01@mootx01", homeDirectory: home))

        // Legacy shared marketplaces can be installed by Codex from their
        // Claude discovery manifest; ownership detection must still converge
        // those installs to the native Codex package.
        let manifest = home.appendingPathComponent(
            ".codex/plugins/cache/mootx01/mootx01/1.1.0-beta-19/.claude-plugin/plugin.json")
        try FileManager.default.createDirectory(at: manifest.deletingLastPathComponent(), withIntermediateDirectories: true)
        try #"{"name":"mootx01","version":"1.1.0-beta-19"}"#.write(
            to: manifest, atomically: true, encoding: .utf8)
        #expect(PluginDetector.ownsCodexConnection(pluginID: "mootx01@mootx01", homeDirectory: home))
        #expect(PluginDetector.codexInstalledVersion(homeDirectory: home) == "1.1.0-beta-19")
    }
}
