// PluginDedupeTests+StalePackage.swift
//
// MootInstallerCoreTests: PluginDedupeTests' plugin-owned client with a stale on-disk
// package (Defect A fixture) and the CLI-runner double it alone uses.

import Testing
import Foundation
@testable import MootInstallerCore

extension PluginDedupeTests {

    /// Test double for `ClaudeCLIRunning`, local to this file — the one in
    /// InstallDepthTests+StrandedCache.swift is `private` (file-scoped) and unreachable
    /// here. `@unchecked Sendable` is safe: driven synchronously,
    /// single-threaded.
    private final class FakeClaudeCLIRunner: ClaudeCLIRunning, @unchecked Sendable {
        private(set) var invokedArguments: [[String]] = []
        func run(arguments: [String]) -> Bool {
            invokedArguments.append(arguments)
            return true
        }
    }

    /// Regression fixture: plugin installed+enabled (ownsConnection true) AND a
    /// stale stdio-era package already on disk (`.mcp.json` with
    /// `command: mootx01, args: [serve]`, from the legacy direct-entry design).
    /// The install loop must count the plugin-owned client as installed: a `continue`
    /// that skips it without appending to `installed` makes the depth pass's
    /// `installed.contains(client.displayName)` filter silently exclude claude-code,
    /// so the plugin package and Claude Code's cached snapshot never converge.
    ///
    /// This drives the same two calls `run()`'s code path makes once
    /// a plugin-owned client is (correctly) counted as installed:
    /// `Installer.dedupeDirectEntry` (must find no competing direct entry)
    /// and `DepthInstaller.apply(depth: .plugin, ...)` (must rewrite the
    /// stale package to the current HTTP-shaped manifest and invoke the
    /// stranded-cache CLI-update seam, since the plugin is already
    /// installed).
    @Test("Defect A fixture: plugin-owned client with a stale on-disk package is rematerialized, not skipped")
    func pluginOwnedClientWithStalePackageIsRematerialized() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        try writeInstalledPlugins(home: home, plugins: [pluginID])
        try writeSettings(home: home, json: #"{"enabledPlugins":{"mootx01@mootx01":true}}"#)
        #expect(PluginDetector.ownsConnection(pluginID: pluginID, homeDirectory: home),
                "fixture setup: plugin must be connection-owning")

        // Seed the stale stdio-era package on
        // disk, from the legacy direct-entry design, not the current HTTP-shaped .mcp.json.
        let host = try #require(InstallBundle.embedded.host(forClientID: "claude-code"))
        let pluginDir = DepthInstaller.pluginInstallDirectory(host: host, homeDirectory: home)
        try FileManager.default.createDirectory(at: pluginDir, withIntermediateDirectories: true)
        let staleMCP: [String: Any] = [
            "mcpServers": ["mootx01": ["command": "mootx01", "args": ["serve"]]]
        ]
        try JSONSerialization.data(withJSONObject: staleMCP)
            .write(to: pluginDir.appendingPathComponent(".mcp.json"))

        // Step 1 of run()'s plugin-owned branch: dedupe — no direct entry
        // exists to remove or retain, and none must be written.
        let dedupeOutcome = try Installer.dedupeDirectEntry(
            client: client, homeDirectory: home, workingDirectory: home, local: false
        )
        #expect(dedupeOutcome == .none, "no prior direct entry in this fixture; expected .none")

        // Step 2: the depth pass runs for this client too.
        let fake = FakeClaudeCLIRunner()
        let result = try DepthInstaller.apply(
            clientID: "claude-code", depth: .plugin, homeDirectory: home,
            binaryPath: "/safe/bin/mootx01", claudeCLIRunner: fake
        )
        guard case .plugin = result else {
            Issue.record("expected .plugin outcome, got \(result)"); return
        }

        let rewrittenData = try Data(contentsOf: pluginDir.appendingPathComponent(".mcp.json"))
        let rewritten = try JSONSerialization.jsonObject(with: rewrittenData) as? [String: Any]
        let server = (rewritten?["mcpServers"] as? [String: Any])?[MCPClients.pluginServerName] as? [String: Any]
        #expect(server?["type"] as? String == "http",
                "the stale stdio manifest must have converged to the current HTTP-shaped entry; got: \(String(describing: rewritten))")
        #expect(server?["command"] == nil,
                "the stale bare `command: mootx01` placeholder must be gone")

        // The stranded-cache refresh must have
        // invoked the CLI-update seam, since the plugin is already installed.
        // The fixture's cache carries no .mcp.json, so after the version-only
        // update the refresh reads it as stale and rebuilds it by reinstalling.
        #expect(fake.invokedArguments.map { $0[1] } == ["update", "uninstall", "install"],
                "rematerializing an already-installed plugin must invoke `claude plugin update`")

        // No direct entry must exist — the plugin still owns the connection.
        #expect(try directEntry(client: client, home: home) == nil,
                "a plugin-owned client must never gain a competing direct entry from the depth pass")
    }
}
