// PluginDedupeTests+PluginDetector.swift
//
// MootInstallerCoreTests: PluginDedupeTests' PluginDetector tests (isPluginInstalled,
// isPluginEnabled, ownsConnection(pluginID:)).

import Testing
import Foundation
@testable import MootInstallerCore

extension PluginDedupeTests {

    // MARK: - PluginDetector

    @Test("isPluginInstalled is false when installed_plugins.json is absent")
    func detectorFalseWhenAbsent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        #expect(!PluginDetector.isPluginInstalled(pluginID: pluginID, homeDirectory: home))
    }

    @Test("isPluginInstalled is false when the plugin key is absent")
    func detectorFalseWhenOtherPluginsOnly() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeInstalledPlugins(home: home, plugins: ["startup-advisor@awesome-skills"])
        #expect(!PluginDetector.isPluginInstalled(pluginID: pluginID, homeDirectory: home))
    }

    @Test("isPluginInstalled is false when the plugin's entry array is empty")
    func detectorFalseWhenEmptyArray() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let path = home.appendingPathComponent(".claude/plugins/installed_plugins.json")
        try FileManager.default.createDirectory(at: path.deletingLastPathComponent(), withIntermediateDirectories: true)
        try #"{"version":2,"plugins":{"mootx01@mootx01":[]}}"#
            .write(to: path, atomically: true, encoding: .utf8)
        #expect(!PluginDetector.isPluginInstalled(pluginID: pluginID, homeDirectory: home))
    }

    @Test("isPluginInstalled is true when the plugin has at least one installed entry")
    func detectorTrueWhenInstalled() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeInstalledPlugins(home: home, plugins: [pluginID])
        #expect(PluginDetector.isPluginInstalled(pluginID: pluginID, homeDirectory: home))
    }

    // MARK: - isPluginEnabled / ownsConnection

    @Test("isPluginEnabled is false when settings.json is absent")
    func enabledFalseWhenSettingsAbsent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        #expect(!PluginDetector.isPluginEnabled(pluginID: pluginID, homeDirectory: home))
    }

    @Test("isPluginEnabled is false when enabledPlugins is absent from settings.json")
    func enabledFalseWhenKeyAbsent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeSettings(home: home, json: #"{"editorMode":"vim"}"#)
        #expect(!PluginDetector.isPluginEnabled(pluginID: pluginID, homeDirectory: home))
    }

    @Test("isPluginEnabled is false when the plugin's entry is explicitly false")
    func enabledFalseWhenExplicitlyDisabled() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":false}}"#)
        #expect(!PluginDetector.isPluginEnabled(pluginID: pluginID, homeDirectory: home))
    }

    @Test("isPluginEnabled is false when settings.json is malformed")
    func enabledFalseWhenMalformed() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeSettings(home: home, json: "not json at all {{{")
        #expect(!PluginDetector.isPluginEnabled(pluginID: pluginID, homeDirectory: home))
    }

    @Test("isPluginEnabled is true when the plugin's entry is explicitly true")
    func enabledTrueWhenEnabled() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":true,"startup-advisor@awesome-skills":true}}"#)
        #expect(PluginDetector.isPluginEnabled(pluginID: pluginID, homeDirectory: home))
    }

    @Test("ownsConnection is false when installed but disabled")
    func ownsConnectionFalseWhenDisabled() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeInstalledPlugins(home: home, plugins: [pluginID])
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":false}}"#)
        #expect(PluginDetector.isPluginInstalled(pluginID: pluginID, homeDirectory: home))
        #expect(!PluginDetector.ownsConnection(pluginID: pluginID, homeDirectory: home))
    }

    @Test("ownsConnection is false when installed but settings.json is absent (fail closed)")
    func ownsConnectionFalseWhenSettingsAbsent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeInstalledPlugins(home: home, plugins: [pluginID])
        #expect(!PluginDetector.ownsConnection(pluginID: pluginID, homeDirectory: home))
    }

    @Test("ownsConnection is true when installed and enabled")
    func ownsConnectionTrueWhenInstalledAndEnabled() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeInstalledPlugins(home: home, plugins: [pluginID])
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":true}}"#)
        #expect(PluginDetector.ownsConnection(pluginID: pluginID, homeDirectory: home))
    }

    @Test("ownsConnection is false when enabled but never installed")
    func ownsConnectionFalseWhenNotInstalled() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":true}}"#)
        #expect(!PluginDetector.ownsConnection(pluginID: pluginID, homeDirectory: home))
    }
}
