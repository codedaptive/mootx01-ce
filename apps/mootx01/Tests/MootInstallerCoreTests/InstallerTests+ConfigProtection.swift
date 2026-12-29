// InstallerTests+ConfigProtection.swift
//
// Installer tests: an unknown config extension is refused untouched, and an
// existing config is backed up before install while a fresh file is not.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    @Test("an unknown config extension is refused without changing its bytes")
    func unknownConfigExtensionIsRefusedAndLeftUntouched() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClient(
            id: "unknown-format", displayName: "Unknown Format", configPath: "client.cfg",
            serverName: "mootx01", supportsLocalHTTP: true)
        let config = home.appendingPathComponent(client.configPath)
        let original = Data("[client]\r\nkeep = original\r\n".utf8)
        try original.write(to: config)

        do {
            try Installer.install(
                client: client, binaryPath: "/bin/mootx01", daemonURL: MootPaths.residentEndpointURL,
                homeDirectory: home, workingDirectory: home, local: false)
            Issue.record("an unknown config extension must be refused")
        } catch InstallerError.unsupportedConfigFormat(let format, let name, let path) {
            #expect(format == "cfg")
            #expect(name == client.displayName)
            #expect(path == config.path)
        }
        #expect(try Data(contentsOf: config) == original)
    }

    // MARK: - §4.2 backups

    @Test("install backs up an existing config; fresh files are exempt")
    func installBacksUpExistingConfig() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        let configURL = home.appendingPathComponent(client.configPath)
        try #"{"existing": true}"#.write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.install(
            client: client, binaryPath: "/b", daemonURL: "http://127.0.0.1:4242",
            homeDirectory: home, workingDirectory: home, local: false)

        let baks = try FileManager.default.contentsOfDirectory(atPath: home.path)
            .filter { $0.hasPrefix(".claude.json.bak-") }
        #expect(baks.count == 1)
        let bak = try String(contentsOf: home.appendingPathComponent(baks[0]), encoding: .utf8)
        #expect(bak == #"{"existing": true}"#)

        // Fresh file: no backup.
        let home2 = try makeSandboxHome()
        defer { cleanupSandbox(home2) }
        try Installer.install(
            client: client, binaryPath: "/b", daemonURL: "http://127.0.0.1:4242",
            homeDirectory: home2, workingDirectory: home2, local: false)
        let baks2 = try FileManager.default.contentsOfDirectory(atPath: home2.path)
            .filter { $0.contains(".bak-") }
        #expect(baks2.isEmpty)
    }
}
