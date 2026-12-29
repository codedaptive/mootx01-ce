// ClientConfigTests.swift
//
// Verifies the shape of the MCPServerEntryBuilder stdio entry and the
// localConfigPath values that drive --local mode. It also covers MCPClient.wired
// on a CRLF Codex config.toml. Production install paths
// do not use MCPServerEntryBuilder (Installer+MergeIntoJSONConfig.swift writes client config
// directly); only this suite references it.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Client config & MCP server entries")
struct ClientConfigTests {

    @Test func supportedClientsCoverLaunchPlanClients() {
        let ids = MCPClients.supported.map { $0.id }
        #expect(ids.contains("claude-desktop"))
        #expect(ids.contains("claude-code"))
        #expect(ids.contains("cursor"))
        #expect(ids.contains("cline"))
        #expect(ids.contains("continue"))
        #expect(ids.contains("grok"))
        #expect(ids.count == 12)
        #expect(ids.contains("codex"))
    }

    @Test func allClientsShareTheSameServerName() {
        for client in MCPClients.supported {
            #expect(client.serverName == MCPClients.serverName)
        }
    }

    @Test func entryUsesAbsoluteBinaryPath() {
        let entry = MCPServerEntryBuilder.entry(
            binaryPath: "/Users/test/.mootx01/bin/mootx01"
        )
        #expect(entry.command == "/Users/test/.mootx01/bin/mootx01")
        #expect(entry.args.isEmpty)
        #expect(entry.env.isEmpty)
    }

    @Test func entryJSONIsStableSortedKeys() throws {
        let json = try MCPServerEntryBuilder.entryJSON(
            binaryPath: "/abs/path/mootx01"
        )
        // Sorted-keys formatting produces stable JSON output across runs.
        // If JSONEncoder ever loses the sortedKeys option the key order
        // becomes insertion-order and diff churn returns; lock it in.
        #expect(
            json ==
            "{\"args\":[],\"command\":\"/abs/path/mootx01\",\"env\":{}}"
        )
    }

    // MARK: - localConfigPath (--local mode)

    @Test func onlyClaudeCodeHasNonNilLocalConfigPath() {
        // Only Claude Code supports project-local scoping (.mcp.json).
        // All other clients are global-only; their localConfigPath must
        // be nil so `mootx01 install --location local` leaves them on
        // their global config paths.
        for client in MCPClients.supported where client.id != "claude-code" {
            #expect(
                client.localConfigPath == nil,
                "\(client.displayName) (\(client.id)) should have nil localConfigPath — only Claude Code supports project-local scoping"
            )
        }
    }

    @Test func grokCLIIsCodexTwinTOMLHTTP() throws {
        let client = try #require(
            MCPClients.supported.first(where: { $0.id == "grok" }),
            "grok not found in MCPClients.supported"
        )
        #expect(client.displayName == "Grok CLI")
        #expect(client.configPath == ".grok/config.toml")
        #expect(client.detectPath == ".grok")
        #expect(client.supportsLocalHTTP)
        #expect(client.httpEntryIncludesType == false)
        #expect(client.useProxyBridge == false)
        #expect(client.localConfigPath == nil)
    }

    @Test func claudeCodeLocalConfigPathIsDotMCPJson() throws {
        let client = try #require(
            MCPClients.supported.first(where: { $0.id == "claude-code" }),
            "claude-code not found in MCPClients.supported"
        )
        // Claude Code reads .mcp.json from the project root for project-local
        // servers. The installer writes this file when --local is passed.
        #expect(client.localConfigPath == ".mcp.json")
    }

    // MARK: - MCPClient.wired on a CRLF config.toml

    @Test("a CRLF Codex config.toml with the mootx01 table header counts as wired")
    func tomlWiredDetectsCrlfTableHeader() throws {
        let home = try makeSandboxHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let client = try #require(
            MCPClients.supported.first(where: { $0.id == "codex" }),
            "codex not found in MCPClients.supported"
        )
        let configURL = home.appendingPathComponent(".codex/config.toml")
        try FileManager.default.createDirectory(
            at: configURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        try [
            "model = \"o3\"",
            "",
            "[mcp_servers.mootx01]",
            "url = \"http://127.0.0.1:4242\"",
            "",
        ].joined(separator: "\r\n").write(to: configURL, atomically: true, encoding: .utf8)
        #expect(client.wired(homeDirectory: home),
                "the CRLF header line must match the mootx01 table header")
    }

    private func makeSandboxHome() throws -> URL {
        let url = FileManager.default.temporaryDirectory
            .appendingPathComponent("client-config-test-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }
}
