// PluginDedupeTests+FourStateMatrix.swift
//
// MootInstallerCoreTests: PluginDedupeTests' four-state matrix (plugin present/absent
// × prior direct entry present/absent).

import Testing
import Foundation
@testable import MootInstallerCore

extension PluginDedupeTests {

    // MARK: - Four-state matrix: plugin present/absent × prior direct entry present/absent

    /// State 1: plugin absent, no prior entry — normal install wires the
    /// direct entry (the pre-existing, unchanged install path).
    @Test("state 1: no plugin, no prior entry -> normal install wires the client")
    func stateNoPluginNoPriorEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!

        #expect(!PluginDetector.isPluginInstalled(pluginID: pluginID, homeDirectory: home))

        try Installer.install(
            client: client, binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: home, local: false
        )
        #expect(try directEntry(client: client, home: home) != nil)
    }

    /// State 2: plugin absent, prior direct entry present — normal install
    /// re-wires in place (dedupe never triggers when there is no plugin).
    @Test("state 2: no plugin, prior entry present -> normal install re-wires in place")
    func stateNoPluginPriorEntryPresent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!

        try Installer.install(
            client: client, binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: home, local: false
        )
        #expect(!PluginDetector.isPluginInstalled(pluginID: pluginID, homeDirectory: home))

        // Re-run install (simulating a second `mootx01 install` with no
        // plugin yet present) — the entry survives, re-wired in place.
        try Installer.install(
            client: client, binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: home, local: false
        )
        #expect(try directEntry(client: client, home: home) != nil)
    }

    /// State 3: plugin present, no prior direct entry — dedupe is a no-op
    /// (`.none`); the config gains no direct entry.
    @Test("state 3: plugin present, no prior entry -> dedupe is a no-op, no direct entry written")
    func statePluginPresentNoPriorEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        try writeInstalledPlugins(home: home, plugins: [pluginID])

        #expect(PluginDetector.isPluginInstalled(pluginID: pluginID, homeDirectory: home))
        let outcome = try Installer.dedupeDirectEntry(
            client: client, homeDirectory: home, workingDirectory: home, local: false
        )
        #expect(outcome == .none)
        #expect(try directEntry(client: client, home: home) == nil)
    }

    /// State 4: plugin present, prior direct entry present (ours, default
    /// database) — dedupe removes it so the plugin is the sole connection.
    @Test("state 4: plugin present, prior ours-default entry -> removed")
    func statePluginPresentPriorOursDefaultEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!

        // Prior install wrote a direct HTTP entry (ours, default database —
        // HTTP entries carry no env and cannot disagree about the database).
        try Installer.install(
            client: client, binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: home, local: false
        )
        #expect(try directEntry(client: client, home: home) != nil)

        try writeInstalledPlugins(home: home, plugins: [pluginID])
        let outcome = try Installer.dedupeDirectEntry(
            client: client, homeDirectory: home, workingDirectory: home, local: false
        )
        #expect(outcome == .removedOursDefault)
        #expect(try directEntry(client: client, home: home) == nil)
    }
}
