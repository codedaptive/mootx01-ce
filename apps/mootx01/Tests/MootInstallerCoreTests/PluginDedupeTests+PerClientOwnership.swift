// PluginDedupeTests+PerClientOwnership.swift
//
// MootInstallerCoreTests: PluginDedupeTests' per-client registry dispatch tests
// (pluginOwnedClients, ownsConnection(clientID:)).

import Testing
import Foundation
@testable import MootInstallerCore

extension PluginDedupeTests {

    // MARK: - pluginOwnedClients / ownsConnection(clientID:)
    //
    // Per-client dispatch: each mapped client is checked against its own
    // host's registry. Claude Code reads installed_plugins.json plus
    // settings.json; Codex reads config.toml plus the versioned package cache.
    // A client absent from pluginOwnedClients never owns a connection.

    @Test("pluginOwnedClients maps exactly claude-code and codex to mootx01@mootx01")
    func pluginOwnedClientsIsExactlyClaudeAndCodex() {
        #expect(PluginDetector.pluginOwnedClients == [
            "claude-code": "mootx01@mootx01",
            "codex": "mootx01@mootx01",
        ])
    }

    @Test("ownsConnection(clientID: claude-code) is false on an empty home and true once installed and enabled")
    func ownsConnectionClaudeCodeFollowsClaudeRegistry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        #expect(!PluginDetector.ownsConnection(clientID: "claude-code", homeDirectory: home),
                "an empty home owns no connection")
        try writeInstalledPlugins(home: home, plugins: [pluginID])
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":true}}"#)
        #expect(PluginDetector.ownsConnection(clientID: "claude-code", homeDirectory: home))
    }

    @Test("ownsConnection(clientID: codex) needs the enabled config AND a cached versioned manifest")
    func ownsConnectionCodexRequiresConfigAndCacheManifest() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeCodexConfigEnabled(home: home)
        #expect(!PluginDetector.ownsConnection(clientID: "codex", homeDirectory: home),
                "an enabled config with no cached manifest owns no connection")
        try writeCodexCacheManifest(home: home, version: "1.0.15")
        #expect(PluginDetector.ownsConnection(clientID: "codex", homeDirectory: home))
    }

    @Test("ownsConnection(clientID: codex) is false when config.toml disables the plugin, even with a cached versioned manifest")
    func ownsConnectionCodexFalseWhenConfigDisabledWithCacheManifest() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeCodexConfig(home: home, text: "[plugins.\"\(pluginID)\"]\nenabled = false\n")
        try writeCodexCacheManifest(home: home, version: "1.0.15")
        #expect(PluginDetector.codexInstalledVersion(pluginID: pluginID, homeDirectory: home) == "1.0.15", "control: the cached manifest must be live")
        #expect(!PluginDetector.ownsConnection(clientID: "codex", homeDirectory: home),
                "a disabled plugin must not own the connection even with a cached manifest")
    }

    @Test("ownsConnection(clientID: cursor) is false even when both mapped clients own the connection")
    func ownsConnectionUnmappedClientIsFalseWithBothRegistries() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeInstalledPlugins(home: home, plugins: [pluginID])
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":true}}"#)
        try writeCodexConfigEnabled(home: home)
        try writeCodexCacheManifest(home: home, version: "1.0.15")
        // Fixture guard: both mapped clients own the connection in this home,
        // so the cursor result is decided by the table, not by missing fixtures.
        #expect(PluginDetector.ownsConnection(clientID: "claude-code", homeDirectory: home))
        #expect(PluginDetector.ownsConnection(clientID: "codex", homeDirectory: home))
        #expect(!PluginDetector.ownsConnection(clientID: "cursor", homeDirectory: home))
    }

    @Test("branch defence: each client reads only its own host's registry")
    func ownsConnectionRejectsOtherHostsFixtures() throws {
        let claudeOnly = try makeSandboxHome()
        defer { cleanupSandbox(claudeOnly) }
        try writeInstalledPlugins(home: claudeOnly, plugins: [pluginID])
        try writeSettings(home: claudeOnly, json: #"{"enabledPlugins":{"mootx01@mootx01":true}}"#)
        #expect(!PluginDetector.ownsConnection(clientID: "codex", homeDirectory: claudeOnly),
                "Claude plugin fixtures alone must not make codex connection-owning")

        let codexOnly = try makeSandboxHome()
        defer { cleanupSandbox(codexOnly) }
        try writeCodexConfigEnabled(home: codexOnly)
        try writeCodexCacheManifest(home: codexOnly, version: "1.0.15")
        #expect(!PluginDetector.ownsConnection(clientID: "claude-code", homeDirectory: codexOnly),
                "Codex plugin fixtures alone must not make claude-code connection-owning")
    }
}
