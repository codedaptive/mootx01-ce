// InstallDepthTests+PluginDirectoryGate.swift
//
// The upgrade rematerialization gate (hostsWithExistingPluginDirectory), plugin
// directory naming, and MCP-only clients degrading to server.
// Part of the InstallDepthTests suite (described in InstallDepthTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallDepthTests {

    // MARK: - hostsWithExistingPluginDirectory (upgrade rematerialization gate)

    /// Direct test of the gating logic behind `mootx01 upgrade`'s plugin
    /// rematerialization pass. A host that already has a plugin
    /// directory on disk must be returned (so `UpgradeCommand` reruns
    /// `apply` and converges it); a plugin-capable host with NO existing
    /// directory must NOT be returned — an upgrade never CREATES a new
    /// plugin-depth install for a host that never had one.
    @Test("hostsWithExistingPluginDirectory returns only hosts with a plugin dir already on disk")
    func hostsWithExistingPluginDirectoryGate() throws {
        let home = sandbox()
        defer { cleanup(home) }

        // No plugin-capable host has a directory yet.
        #expect(DepthInstaller.hostsWithExistingPluginDirectory(homeDirectory: home).isEmpty)

        // Seed claude-code as an EXISTING plugin-depth install (as if
        // `mootx01 install --mode plugin` ran previously for it only).
        _ = try DepthInstaller.apply(
            clientID: "claude-code", depth: .plugin, homeDirectory: home, binaryPath: "/safe/bin/mootx01")

        let gated = DepthInstaller.hostsWithExistingPluginDirectory(homeDirectory: home)
        #expect(gated.map(\.id) == ["claude-code"],
                "only the host with an existing plugin dir must be gated in; got: \(gated.map(\.id))")

        // cursor is plugin-capable but was never installed — it must not
        // appear, and its plugin directory must not exist.
        let cursorHost = try #require(InstallBundle.embedded.host(forClientID: "cursor"))
        let cursorDir = DepthInstaller.pluginInstallDirectory(host: cursorHost, homeDirectory: home)
        #expect(!FileManager.default.fileExists(atPath: cursorDir.path))
    }

    @Test("hosts sharing the ~/.agents root get their own plugin directory; a host with its own root keeps the plain name")
    func hostsSharingTheAgentsRootGetTheirOwnDirectory() throws {
        let home = sandbox()
        defer { cleanup(home) }
        let codex = try #require(InstallBundle.embedded.host(forClientID: "codex"))
        let copilot = try #require(InstallBundle.embedded.host(forClientID: "github-copilot"))
        let claude = try #require(InstallBundle.embedded.host(forClientID: "claude-code"))
        let codexDir = DepthInstaller.pluginInstallDirectory(host: codex, homeDirectory: home)
        let copilotDir = DepthInstaller.pluginInstallDirectory(host: copilot, homeDirectory: home)
        #expect(codexDir != copilotDir, "two hosts on ~/.agents must not share one package directory")
        #expect(codexDir.lastPathComponent == "mootx01-plugin-codex")
        #expect(copilotDir.lastPathComponent == "mootx01-plugin-github-copilot")
        #expect(DepthInstaller.pluginInstallDirectory(host: claude, homeDirectory: home)
                == home.appendingPathComponent(".claude/mootx01-plugin", isDirectory: true))
    }

    @Test("MCP-only client (claude-desktop) degrades to server at any depth")
    func mcpOnlyDegradesToServer() throws {
        let home = sandbox()
        defer { cleanup(home) }
        #expect(try DepthInstaller.apply(clientID: "claude-desktop", depth: .plugin, homeDirectory: home, binaryPath: "/safe/bin/mootx01") == .server)
        #expect(try DepthInstaller.apply(clientID: "kiro", depth: .skills, homeDirectory: home, binaryPath: "/safe/bin/mootx01") == .server)
    }
}
