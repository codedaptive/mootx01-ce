// InstallerTests+OpenCode.swift
//
// Installer tests: opencode schema and .jsonc preference.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - opencode (schema: top-level "mcp", type:"remote", .jsonc preference)

    @Test("opencode writes a remote url entry under the top-level mcp key")
    func opencodeUsesMcpKeyAndCommandEntry() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "opencode" }!

        try Installer.install(
            client: client, binaryPath: "/b", daemonURL: "http://127.0.0.1:4242",
            homeDirectory: home, workingDirectory: home, local: false)

        let configURL = home.appendingPathComponent(client.configPath)
        let obj = try JSONSerialization.jsonObject(
            with: Data(contentsOf: configURL)) as? [String: Any]
        // Opencode config uses the top-level "mcp" key (not "mcpServers").
        #expect(obj?["mcpServers"] == nil)
        let entry = (obj?["mcp"] as? [String: Any])?["mootx01"] as? [String: Any]
        // Opencode's schema-verified remote shape targeting the resident
        // daemon (accepted loopback posture).
        #expect(entry?["type"] as? String == "remote")
        #expect(entry?["url"] as? String == "http://127.0.0.1:4242")
        #expect(entry?["command"] == nil, "remote entry carries no command field")
        #expect(client.wired(homeDirectory: home))

        try Installer.uninstall(
            client: client, homeDirectory: home, workingDirectory: home, local: false)
        #expect(!client.wired(homeDirectory: home))
    }

    @Test("opencode prefers an existing opencode.jsonc")
    func opencodePrefersJsonc() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "opencode" }!
        let jsonc = home.appendingPathComponent(".config/opencode/opencode.jsonc")
        try FileManager.default.createDirectory(
            at: jsonc.deletingLastPathComponent(), withIntermediateDirectories: true)
        try #"{"$schema": "https://opencode.ai/config.json"}"#
            .write(to: jsonc, atomically: true, encoding: .utf8)

        try Installer.install(
            client: client, binaryPath: "/b", daemonURL: "http://127.0.0.1:4242",
            homeDirectory: home, workingDirectory: home, local: false)

        // Wrote into the .jsonc; did NOT create a second opencode.json.
        let json = home.appendingPathComponent(".config/opencode/opencode.json")
        #expect(!FileManager.default.fileExists(atPath: json.path))
        let obj = try JSONSerialization.jsonObject(
            with: Data(contentsOf: jsonc)) as? [String: Any]
        #expect((obj?["mcp"] as? [String: Any])?["mootx01"] != nil)
        #expect(obj?["$schema"] as? String == "https://opencode.ai/config.json")
    }
}
