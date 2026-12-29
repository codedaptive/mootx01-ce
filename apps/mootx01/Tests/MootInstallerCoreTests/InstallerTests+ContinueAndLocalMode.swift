// InstallerTests+ContinueAndLocalMode.swift
//
// Installer tests: Continue YAML install and Claude Code --local mode.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - Continue YAML

    @Test("install writes a valid YAML file for Continue")
    func installContinueWritesYAML() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "continue" }!
        let binaryPath = "/usr/local/bin/mootx01"

        try Installer.install(
            client: client, binaryPath: binaryPath,
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: URL(fileURLWithPath: "/tmp"),
            local: false
        )

        let configURL = home.appendingPathComponent(client.configPath)
        let content = try String(contentsOf: configURL, encoding: .utf8)
        // Continue rides the resident daemon over streamable-http (accepted
        // loopback posture).
        #expect(content == "type: streamable-http\nurl: \(MootPaths.residentEndpointURL)\n")
    }

    // MARK: - Claude Code --local mode

    @Test("install in local mode writes to .mcp.json in workingDirectory")
    func installLocalModeCaudeCode() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let cwd = try makeSandboxHome()
        defer { cleanupSandbox(cwd) }

        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        try Installer.install(
            client: client, binaryPath: "/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: cwd, local: true
        )

        let localConfig = cwd.appendingPathComponent(".mcp.json")
        #expect(FileManager.default.fileExists(atPath: localConfig.path))
    }
}
