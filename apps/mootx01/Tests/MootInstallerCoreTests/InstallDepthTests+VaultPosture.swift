// InstallDepthTests+VaultPosture.swift
//
// Vault posture propagation into plugin-owned MCP connections.
// Part of the InstallDepthTests suite (described in InstallDepthTests.swift).

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallDepthTests {

    // MARK: - vault posture propagation (plugin-owned MCP connections)

    /// an HTTP-shaped plugin entry (claude-code's
    /// `.mcp.json`, plugin-owned MCP connections) must NOT get an env block even under
    /// vault-off — client-side env on an HTTP entry is inert (the resident
    /// daemon is the actual server, and it carries the vault posture in its
    /// own launchd environment, wired independently at daemon-registration
    /// time).
    @Test("vault-off does NOT inject env into an HTTP-shaped plugin entry (Defect 2)")
    func vaultOffSkipsHTTPShapedEntry() throws {
        let home = sandbox()
        defer { cleanup(home) }
        let outcome = try DepthInstaller.apply(
            clientID: "claude-code",
            depth: .plugin,
            homeDirectory: home,
            binaryPath: "/safe/bin/mootx01",
            vaultOff: true
        )
        guard case let .plugin(path) = outcome else {
            Issue.record("expected .plugin, got \(outcome)"); return
        }
        let root = URL(fileURLWithPath: path)

        let mcpURL = root.appendingPathComponent(".mcp.json")
        let mcpData = try Data(contentsOf: mcpURL)
        let mcp = try #require(
            try? JSONSerialization.jsonObject(with: mcpData) as? [String: Any],
            ".mcp.json must be valid JSON"
        )
        let servers = mcp["mcpServers"] as? [String: Any]
        let server = servers?[MCPClients.pluginServerName] as? [String: Any]
        #expect(server?["command"] == nil, "claude-code's plugin entry must remain HTTP-shaped")
        #expect(server?["env"] == nil,
                "HTTP-shaped entries must never get a client-side env block — it is inert")
        #expect(server?["type"] as? String == "http")
        #expect(server?["url"] != nil)

        // Plugin-metadata JSON (no mcpServers) must not gain a spurious env key.
        let metaURL = root.appendingPathComponent(".claude-plugin/plugin.json")
        let metaData = try Data(contentsOf: metaURL)
        let meta = try #require(
            try? JSONSerialization.jsonObject(with: metaData) as? [String: Any],
            ".claude-plugin/plugin.json must be valid JSON"
        )
        #expect(meta["env"] == nil,
                "plugin-metadata JSON without mcpServers must not be patched")

        // SKILL.md must be present and unmodified.
        let skillURL = root.appendingPathComponent("skills/mootx01-memory/SKILL.md")
        #expect(FileManager.default.fileExists(atPath: skillURL.path))
    }

    /// Direct unit coverage of `injectVaultEnv`'s shape check: a
    /// synthetic command/stdio-shaped entry (the proxy-bridge fallback
    /// shape — dead for every host reachable through `installPlugin` currently,
    /// but the mechanism
    /// itself must still behave correctly if a host ever uses it)
    /// still gets `MOOTX01_VAULT=0` injected; an HTTP-shaped entry does not.
    @Test("injectVaultEnv still patches a command-shaped entry; skips an HTTP-shaped one")
    func injectVaultEnvShapeCheck() {
        // Entries are keyed under pluginServerName ("memory") — injectVaultEnv looks
        // up by MCPClients.pluginServerName; entries under any other key are untouched.
        let commandEntry = """
        {"mcpServers":{"memory":{"command":"mootx01","args":["proxy"]}}}
        """
        let patched = DepthInstaller.injectVaultEnv(in: commandEntry, rel: ".mcp.json")
        let patchedObj = try? JSONSerialization.jsonObject(with: Data(patched.utf8)) as? [String: Any]
        let patchedServer = (patchedObj?["mcpServers"] as? [String: Any])?[MCPClients.pluginServerName] as? [String: Any]
        #expect((patchedServer?["env"] as? [String: Any])?["MOOTX01_VAULT"] as? String == "0",
                "a command-shaped entry must still get MOOTX01_VAULT=0 injected")

        let httpEntry = """
        {"mcpServers":{"memory":{"type":"http","url":"http://127.0.0.1:4242"}}}
        """
        let unchanged = DepthInstaller.injectVaultEnv(in: httpEntry, rel: ".mcp.json")
        let unchangedObj = try? JSONSerialization.jsonObject(with: Data(unchanged.utf8)) as? [String: Any]
        let unchangedServer = (unchangedObj?["mcpServers"] as? [String: Any])?[MCPClients.pluginServerName] as? [String: Any]
        #expect(unchangedServer?["env"] == nil, "an HTTP-shaped entry must never gain an env block")
    }

    /// vault-on (the default) must NOT inject an env block — absent MOOTX01_VAULT
    /// means vault-on.
    @Test("vault-on (default) does not inject env block into plugin MCP configs")
    func vaultOnDoesNotInjectEnv() throws {
        let home = sandbox()
        defer { cleanup(home) }
        // Explicit vaultOff: false — same as default, but stated for clarity.
        _ = try DepthInstaller.apply(
            clientID: "claude-code",
            depth: .plugin,
            homeDirectory: home,
            binaryPath: "/safe/bin/mootx01",
            vaultOff: false
        )
        let root = home.appendingPathComponent(".claude/mootx01-plugin")
        let mcpURL = root.appendingPathComponent(".mcp.json")
        let mcpData = try Data(contentsOf: mcpURL)
        let mcp = try #require(
            try? JSONSerialization.jsonObject(with: mcpData) as? [String: Any]
        )
        let servers = mcp["mcpServers"] as? [String: Any]
        let server = servers?[MCPClients.pluginServerName] as? [String: Any]
        #expect(server?["env"] == nil,
                "vault-on must leave env absent (absent = vault-on)")
    }
}
