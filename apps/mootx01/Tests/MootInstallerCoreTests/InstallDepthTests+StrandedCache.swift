// InstallDepthTests+StrandedCache.swift
//
// The stranded Claude Code plugin cache refresh, through an injected CLI runner.
// Part of the InstallDepthTests suite (described in InstallDepthTests.swift).
// One behaviour's tests (the stranded plugin cache refresh), kept together under the small-files test rule.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallDepthTests {

    // MARK: - stranded cache refresh

    /// Test double for `ClaudeCLIRunning`. `@unchecked Sendable` is safe here:
    /// every test using this drives it synchronously, single-threaded.
    private final class FakeClaudeCLIRunner: ClaudeCLIRunning, @unchecked Sendable {
        let shouldSucceed: Bool
        private(set) var invokedArguments: [[String]] = []
        init(shouldSucceed: Bool) { self.shouldSucceed = shouldSucceed }
        func run(arguments: [String]) -> Bool {
            invokedArguments.append(arguments)
            return shouldSucceed
        }
    }

    private func writeInstalledPlugins(home: URL, version: String = "1.0.11") throws {
        let dir = home.appendingPathComponent(".claude/plugins")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let body = """
        {"version":2,"plugins":{"mootx01@mootx01":[{"scope":"user","installPath":"cache/mootx01/mootx01/\(version)","version":"\(version)"}]}}
        """
        try body.write(to: dir.appendingPathComponent("installed_plugins.json"), atomically: true, encoding: .utf8)
    }

    @Test("stranded cache: refresh is invoked when the plugin is already installed")
    func strandedCacheRefreshInvokedWhenInstalled() throws {
        let home = sandbox()
        defer { cleanup(home) }
        try writeInstalledPlugins(home: home)

        let fake = FakeClaudeCLIRunner(shouldSucceed: true)
        let line = DepthInstaller.refreshStrandedPluginCache(
            homeDirectory: home, claudeCLIRunner: fake)
        #expect(fake.invokedArguments == [["plugin", "update", "mootx01@mootx01"]])
        // `claude plugin update` refreshes the
        // on-disk cache only — a running session keeps the old snapshot
        // until restarted, so the SUCCESS path must say so explicitly.
        let unwrapped = try #require(line, "success must yield a user-facing line")
        #expect(unwrapped.contains("restart Claude Code"),
                "success line must tell the user to restart Claude Code")
        #expect(unwrapped.contains("✓"))
    }

    @Test("stranded cache: a cache stale under the same version is reinstalled; a matching cache is left alone")
    func strandedCacheStaleUnderSameVersionIsReinstalled() throws {
        let home = sandbox()
        defer { cleanup(home) }
        try writeInstalledPlugins(home: home, version: "1.1.0-rc1")
        let package = home.appendingPathComponent(".claude/mootx01-plugin", isDirectory: true)
        let cache = home.appendingPathComponent(".claude/plugins/cache/mootx01/mootx01/1.1.0-rc1", isDirectory: true)
        try FileManager.default.createDirectory(at: package, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: cache, withIntermediateDirectories: true)
        try #"{"mcpServers":{"memory":{}}}"#.write(to: package.appendingPathComponent(".mcp.json"), atomically: true, encoding: .utf8)
        try #"{"mcpServers":{"mootx01":{}}}"#.write(to: cache.appendingPathComponent(".mcp.json"), atomically: true, encoding: .utf8)

        let fake = FakeClaudeCLIRunner(shouldSucceed: true)
        let line = try #require(DepthInstaller.refreshStrandedPluginCache(homeDirectory: home, claudeCLIRunner: fake))
        #expect(fake.invokedArguments == [
            ["plugin", "update", "mootx01@mootx01"],
            ["plugin", "uninstall", "mootx01@mootx01"],
            ["plugin", "install", "mootx01@mootx01"],
        ], "a stale cache under the same version is rebuilt by reinstalling")
        #expect(line.contains("✓"))

        try #"{"mcpServers":{"memory":{}}}"#.write(to: cache.appendingPathComponent(".mcp.json"), atomically: true, encoding: .utf8)
        let quiet = FakeClaudeCLIRunner(shouldSucceed: true)
        _ = DepthInstaller.refreshStrandedPluginCache(homeDirectory: home, claudeCLIRunner: quiet)
        #expect(quiet.invokedArguments == [["plugin", "update", "mootx01@mootx01"]], "a matching cache is left alone")
    }

    @Test("stranded cache: a rebuild keeps the enablement the user recorded")
    func strandedCacheRebuildHonoursRecordedEnablement() throws {
        let home = sandbox()
        defer { cleanup(home) }
        try writeInstalledPlugins(home: home, version: "1.1.0-rc1")
        let package = home.appendingPathComponent(".claude/mootx01-plugin", isDirectory: true)
        let cache = home.appendingPathComponent(".claude/plugins/cache/mootx01/mootx01/1.1.0-rc1", isDirectory: true)
        try FileManager.default.createDirectory(at: package, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: cache, withIntermediateDirectories: true)
        try #"{"mcpServers":{"memory":{}}}"#.write(to: package.appendingPathComponent(".mcp.json"), atomically: true, encoding: .utf8)
        try #"{"mcpServers":{"mootx01":{}}}"#.write(to: cache.appendingPathComponent(".mcp.json"), atomically: true, encoding: .utf8)
        let settings = home.appendingPathComponent(".claude/settings.json", isDirectory: false)
        func enabledState() throws -> Any? {
            let root = try JSONSerialization.jsonObject(with: Data(contentsOf: settings)) as? [String: Any]
            return (root?["enabledPlugins"] as? [String: Any])?["mootx01@mootx01"]
        }

        // A recorded disable survives the uninstall + install the rebuild runs.
        try #"{"enabledPlugins":{"mootx01@mootx01":false,"other@m":true},"theme":"dark"}"#
            .write(to: settings, atomically: true, encoding: .utf8)
        let line = try #require(DepthInstaller.refreshStrandedPluginCache(
            homeDirectory: home, claudeCLIRunner: FakeClaudeCLIRunner(shouldSucceed: true)))
        #expect(try enabledState() as? Bool == false, "the recorded disable is put back after the reinstall")
        #expect(line.contains("stays disabled"), "the line says the plugin stayed off: \(line)")
        #expect(line.contains("mootx01 install"), "the line names how to turn it back on: \(line)")
        let root = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: settings)) as? [String: Any])
        #expect(root["theme"] as? String == "dark", "other settings keys are kept")
        #expect((root["enabledPlugins"] as? [String: Any])?["other@m"] as? Bool == true, "other plugins are kept")

        // No recorded disable: the rebuild's install stands and the line is the plain success.
        try #"{"mcpServers":{"mootx01":{}}}"#.write(to: cache.appendingPathComponent(".mcp.json"), atomically: true, encoding: .utf8)
        try #"{"enabledPlugins":{"mootx01@mootx01":true}}"#.write(to: settings, atomically: true, encoding: .utf8)
        let plain = try #require(DepthInstaller.refreshStrandedPluginCache(
            homeDirectory: home, claudeCLIRunner: FakeClaudeCLIRunner(shouldSucceed: true)))
        #expect(try enabledState() as? Bool == true, "an enabled plugin is left enabled")
        #expect(!plain.contains("stays disabled"))
    }

    @Test("stranded cache: refresh is a no-op when the plugin is not yet installed")
    func strandedCacheRefreshNoopWhenNotInstalled() {
        let home = sandbox()
        defer { cleanup(home) }
        let fake = FakeClaudeCLIRunner(shouldSucceed: true)
        let line = DepthInstaller.refreshStrandedPluginCache(
            homeDirectory: home, claudeCLIRunner: fake)
        #expect(fake.invokedArguments.isEmpty, "no stale cache to refresh when the plugin was never installed")
        #expect(line == nil, "nothing to say when the plugin was never installed")
    }

    @Test("stranded cache: a failing runner yields the run-it-yourself instruction")
    func strandedCacheRefreshFailureMessage() throws {
        let home = sandbox()
        defer { cleanup(home) }
        try writeInstalledPlugins(home: home)

        let fake = FakeClaudeCLIRunner(shouldSucceed: false)
        let line = DepthInstaller.refreshStrandedPluginCache(
            homeDirectory: home, claudeCLIRunner: fake)
        let unwrapped = try #require(line, "failure must yield a user-facing line")
        #expect(unwrapped.contains("claude plugin update mootx01@mootx01"),
                "failure line must name the exact command to run")
        #expect(unwrapped.contains("restart Claude Code"))
    }

    @Test("stranded cache: a failing runner never fails the install (plain fallback instruction only)")
    func strandedCacheRefreshFailureDoesNotThrow() throws {
        let home = sandbox()
        defer { cleanup(home) }
        try writeInstalledPlugins(home: home)

        // shouldSucceed: false simulates both "claude CLI absent from PATH"
        // and "claude plugin update exited nonzero" — both fall back to a
        // printed instruction, never a thrown error.
        let fake = FakeClaudeCLIRunner(shouldSucceed: false)
        let outcome = try DepthInstaller.apply(
            clientID: "claude-code", depth: .plugin, homeDirectory: home,
            binaryPath: "/safe/bin/mootx01", claudeCLIRunner: fake
        )
        guard case .plugin = outcome else {
            Issue.record("expected .plugin outcome even when the cache-refresh CLI fails"); return
        }
        #expect(fake.invokedArguments == [["plugin", "update", "mootx01@mootx01"]])
    }

    @Test("stranded cache refresh is reached end-to-end through apply(), not just the standalone function")
    func strandedCacheRefreshReachedThroughApply() throws {
        let home = sandbox()
        defer { cleanup(home) }
        try writeInstalledPlugins(home: home)

        let fake = FakeClaudeCLIRunner(shouldSucceed: true)
        _ = try DepthInstaller.apply(
            clientID: "claude-code", depth: .plugin, homeDirectory: home,
            binaryPath: "/safe/bin/mootx01", claudeCLIRunner: fake
        )
        // The fixture's cache carries no .mcp.json, so after the version-only
        // update the refresh reads it as stale and rebuilds it by reinstalling.
        #expect(fake.invokedArguments.map { $0[1] } == ["update", "uninstall", "install"])
    }

    @Test("stranded cache refresh does not fire for a client other than claude-code")
    func strandedCacheRefreshScopedToClaudeCode() throws {
        let home = sandbox()
        defer { cleanup(home) }
        try writeInstalledPlugins(home: home)  // present, but keyed for a different host's install run

        let fake = FakeClaudeCLIRunner(shouldSucceed: true)
        _ = try DepthInstaller.apply(
            clientID: "cursor", depth: .plugin, homeDirectory: home,
            binaryPath: "/safe/bin/mootx01", claudeCLIRunner: fake
        )
        #expect(fake.invokedArguments.isEmpty, "the stranded-cache refresh is Claude-Code specific")
    }

    /// Acceptance test: "a machine in the exact
    /// broken state (marketplace dir stdio, cache pinned 1.0.11-stdio,
    /// binary upgraded) converges to HTTP-only after `mootx01 install`/
    /// `upgrade` + the plugin update hook + a Claude restart" — exercised
    /// via the injectable seam, matching the acceptance criterion's own
    /// wording.
    @Test("acceptance: a stdio-era plugin install converges to HTTP + cache refresh")
    func stdioEraInstallConvergesToHTTP() throws {
        let home = sandbox()
        defer { cleanup(home) }

        // The broken state under test: a stale hand-written plugin dir with a
        // bare stdio .mcp.json, AND a cache pinned to that stdio manifest.
        let pluginDir = home.appendingPathComponent(".claude/mootx01-plugin")
        try FileManager.default.createDirectory(at: pluginDir, withIntermediateDirectories: true)
        try #"{"mcpServers":{"mootx01":{"command":"mootx01","args":["serve"]}}}"#
            .write(to: pluginDir.appendingPathComponent(".mcp.json"), atomically: true, encoding: .utf8)
        try writeInstalledPlugins(home: home, version: "1.0.11")

        // The exact check `mootx01 upgrade` uses before rematerializing:
        // only hosts that already have a plugin dir get rematerialized.
        let host = try #require(InstallBundle.embedded.host(forClientID: "claude-code"))
        #expect(FileManager.default.fileExists(
            atPath: DepthInstaller.pluginInstallDirectory(host: host, homeDirectory: home).path
        ))

        let fake = FakeClaudeCLIRunner(shouldSucceed: true)
        let outcome = try DepthInstaller.apply(
            clientID: "claude-code", depth: .plugin, homeDirectory: home,
            binaryPath: "/usr/local/bin/mootx01", claudeCLIRunner: fake
        )
        guard case .plugin = outcome else { Issue.record("expected .plugin outcome"); return }

        let mcpText = try String(contentsOf: pluginDir.appendingPathComponent(".mcp.json"), encoding: .utf8)
        #expect(mcpText.contains("\"type\" : \"http\""), "converged package must be HTTP-shaped")
        #expect(!mcpText.contains("\"serve\""), "stdio-era serve entry must not survive rematerialization")
        #expect(fake.invokedArguments.map { $0[1] } == ["update", "uninstall", "install"],
                "the stranded cache must be refreshed as part of convergence; the fixture's cache has no manifest, so it is rebuilt")
    }
}
