// InstallerTests+JSONRoundTrip.swift
//
// Installer tests: install/uninstall round-trip for JSON clients.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - Install / uninstall round-trip (JSON clients)

    @Test("install writes mcpServers entry into non-existent config")
    func installCreatesConfig() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        let binaryPath = "/usr/local/bin/mootx01"
        let cwd = URL(fileURLWithPath: "/tmp")

        try Installer.install(
            client: client,
            binaryPath: binaryPath,
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home,
            workingDirectory: cwd,
            local: false
        )

        let configURL = home.appendingPathComponent(client.configPath)
        let data = try Data(contentsOf: configURL)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let servers = obj?["mcpServers"] as? [String: Any]
        let entry = servers?[client.serverName] as? [String: Any]
        // Accepted CE posture: HTTP-capable clients are wired to the resident daemon's
        // fixed loopback endpoint.
        #expect(entry?["url"] as? String == MootPaths.residentEndpointURL,
                "default client wiring targets the resident daemon endpoint")
        #expect(entry?["command"] == nil, "HTTP-wired client carries no command entry")
    }

    @Test("Claude Desktop gets a stdio command entry pointing at the proxy symlink (no native local-HTTP)")
    func claudeDesktopStaysStdio() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        let binaryPath = "/usr/local/bin/mootx01"
        // Expected proxy symlink path: same directory, "mootx01-proxy" name.
        let proxyPath = "/usr/local/bin/mootx01-proxy"
        try Installer.install(
            client: client, binaryPath: binaryPath,
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: URL(fileURLWithPath: "/tmp"),
            local: false
        )
        let configURL = home.appendingPathComponent(client.configPath)
        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: configURL)) as? [String: Any]
        let entry = (obj?["mcpServers"] as? [String: Any])?[client.serverName] as? [String: Any]
        // Proxy-bridge clients use the bare proxy symlink as command — no args needed.
        // ArgvDispatch maps argv0 "mootx01-proxy" to the proxy subcommand automatically.
        #expect(entry?["command"] as? String == proxyPath,
                "proxy-bridge client must use the mootx01-proxy symlink as its bare command")
        #expect(entry?["args"] == nil,
                "proxy-bridge client must not carry an explicit args array — argv0 dispatch handles routing")
        #expect(entry?["url"] == nil, "stdio client must not get an HTTP url entry")
    }

    @Test("install into existing config merges without losing other keys")
    func installMergesExistingConfig() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        let configURL = home.appendingPathComponent(client.configPath)

        // Pre-existing config with a different server.
        let existing: [String: Any] = [
            "mcpServers": ["other-server": ["command": "/other/bin", "args": [], "env": [:] as [String: String]]]
        ]
        let existingData = try JSONSerialization.data(withJSONObject: existing, options: [.prettyPrinted])
        try FileManager.default.createDirectory(
            at: configURL.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        try existingData.write(to: configURL)

        try Installer.install(
            client: client, binaryPath: "/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: URL(fileURLWithPath: "/tmp"),
            local: false
        )

        let data = try Data(contentsOf: configURL)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let servers = obj?["mcpServers"] as? [String: Any]
        #expect(servers?["other-server"] != nil, "existing server must be preserved")
        #expect(servers?[client.serverName] != nil, "mootx01 entry must be present")
    }

    @Test("install is idempotent: second call leaves config unchanged")
    func installIdempotent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "cursor" }!
        let cwd = URL(fileURLWithPath: "/tmp")

        try Installer.install(client: client, binaryPath: "/bin/mootx01",
                              daemonURL: MootPaths.residentEndpointURL,
                              homeDirectory: home, workingDirectory: cwd, local: false)
        let configURL = home.appendingPathComponent(client.configPath)
        let firstContent = try Data(contentsOf: configURL)

        try Installer.install(client: client, binaryPath: "/bin/mootx01",
                              daemonURL: MootPaths.residentEndpointURL,
                              homeDirectory: home, workingDirectory: cwd, local: false)
        let secondContent = try Data(contentsOf: configURL)

        #expect(firstContent == secondContent)
    }

    @Test("uninstall is a no-op when config file does not exist")
    func uninstallNoOpWhenAbsent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        // Should not throw even when the config doesn't exist.
        try Installer.uninstall(
            client: client, homeDirectory: home,
            workingDirectory: URL(fileURLWithPath: "/tmp"), local: false
        )
    }
}
