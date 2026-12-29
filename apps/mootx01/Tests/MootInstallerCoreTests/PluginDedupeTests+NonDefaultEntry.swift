// PluginDedupeTests+NonDefaultEntry.swift
//
// MootInstallerCoreTests: PluginDedupeTests' non-default entry tests on the dedupe and
// uninstall paths, and uninstall's removal of an ours-default entry.

import Testing
import Foundation
@testable import MootInstallerCore

extension PluginDedupeTests {

    // MARK: - Non-default entry survives untouched and is named

    @Test("plugin present, prior non-default (dev-rig) entry -> retained and named, never removed")
    func nonDefaultEntrySurvivesUntouched() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        let configURL = home.appendingPathComponent(client.configPath)

        // Hand-write a dev-rig direct entry: our server name, but selecting
        // another estate with --db — the plugin-ownership rule's "not ours or non-default".
        let devRigEntry: [String: Any] = [
            "mcpServers": [
                "mootx01": [
                    "command": "/Users/dev/build/mootx01",
                    "args": ["serve", "--db", "rig-a"],
                ] as [String: Any],
            ],
        ]
        try FileManager.default.createDirectory(at: configURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        try JSONSerialization.data(withJSONObject: devRigEntry).write(to: configURL)

        try writeInstalledPlugins(home: home, plugins: [pluginID])
        let outcome = try Installer.dedupeDirectEntry(
            client: client, homeDirectory: home, workingDirectory: home, local: false
        )
        guard case let .retainedForeign(reason, path) = outcome else {
            Issue.record("expected .retainedForeign, got \(outcome)")
            return
        }
        #expect(reason.contains("--db"))
        #expect(path == configURL.path)

        // The entry is untouched byte-for-byte in substance: still present,
        // still selecting its estate.
        let entry = try directEntry(client: client, home: home)
        #expect(entry?["command"] as? String == "/Users/dev/build/mootx01")
        #expect(entry?["args"] as? [String] == ["serve", "--db", "rig-a"])
    }

    /// Same guarantee on the uninstall path (plugin-owned MCP connections: uninstall must not
    /// silently remove non-default/dev entries).
    @Test("uninstall retains a non-default (dev-rig) entry and reports it")
    func uninstallRetainsNonDefaultEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        let configURL = home.appendingPathComponent(client.configPath)

        let devRigEntry: [String: Any] = [
            "mcpServers": [
                "mootx01": [
                    "command": "/Users/dev/build/mootx01",
                    "args": ["serve", "--db=rig-a"],
                ] as [String: Any],
            ],
        ]
        try FileManager.default.createDirectory(at: configURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        try JSONSerialization.data(withJSONObject: devRigEntry).write(to: configURL)

        let outcome = try Installer.uninstall(
            client: client, homeDirectory: home, workingDirectory: home, local: false
        )
        guard case let .retainedForeign(reason, path) = outcome else {
            Issue.record("expected .retainedForeign, got \(outcome)")
            return
        }
        #expect(reason.contains("--db"))
        #expect(path == configURL.path)
        #expect(try directEntry(client: client, home: home) != nil, "non-default entry must survive uninstall")
    }

    /// Uninstall still removes an ours-default entry (regression guard: the
    /// ownership check must not become a no-op for the common case).
    @Test("uninstall removes an ours-default entry as before")
    func uninstallRemovesOursDefaultEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!

        try Installer.install(
            client: client, binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: home, local: false
        )
        let outcome = try Installer.uninstall(
            client: client, homeDirectory: home, workingDirectory: home, local: false
        )
        #expect(outcome == .removed)
        #expect(try directEntry(client: client, home: home) == nil)
    }
}
