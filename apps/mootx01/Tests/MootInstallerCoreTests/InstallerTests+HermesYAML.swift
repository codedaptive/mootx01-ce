// InstallerTests+HermesYAML.swift
//
// Installer tests: Hermes shared YAML merge and remove.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - Hermes shared YAML

    @Test("hermes merge creates the section at EOF when absent")
    func hermesMergeCreatesSection() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "hermes" }!
        let configURL = home.appendingPathComponent(client.configPath)
        try FileManager.default.createDirectory(
            at: configURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        try "model:\n  default: \"x\"\n".write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.install(
            client: client, binaryPath: "/b", daemonURL: "http://127.0.0.1:4242",
            homeDirectory: home, workingDirectory: home, local: false)

        let got = try String(contentsOf: configURL, encoding: .utf8)
        // Hermes rides the resident daemon url (accepted loopback posture).
        #expect(got == "model:\n  default: \"x\"\n\nmcp_servers:\n  mootx01:\n    url: http://127.0.0.1:4242\n")
        #expect(client.wired(homeDirectory: home))
    }

    @Test("hermes merge preserves other servers and replaces a stale entry")
    func hermesMergePreservesOthers() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "hermes" }!
        let configURL = home.appendingPathComponent(client.configPath)
        try FileManager.default.createDirectory(
            at: configURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        let before = "# comment\nmcp_servers:\n  time:\n    command: uvx\n  mootx01:\n    url: http://stale:1\n\ntts:\n  engine: edge\n"
        try before.write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.mergeIntoHermesYAML(
            at: configURL, serverName: "mootx01", binaryPath: "", url: "http://127.0.0.1:4242")

        let got = try String(contentsOf: configURL, encoding: .utf8)
        #expect(got == "# comment\nmcp_servers:\n  mootx01:\n    url: http://127.0.0.1:4242\n  time:\n    command: uvx\n\ntts:\n  engine: edge\n")
    }

    @Test("hermes merge refuses YAML flow style")
    func hermesMergeRefusesFlowStyle() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let configURL = home.appendingPathComponent("config.yaml")
        try "mcp_servers: {}\n".write(to: configURL, atomically: true, encoding: .utf8)
        #expect(throws: InstallerError.self) {
            try Installer.mergeIntoHermesYAML(
                at: configURL, serverName: "mootx01", binaryPath: "", url: "http://u")
        }
    }

    @Test("hermes does not touch the same key under other sections")
    func hermesScopeGuard() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let configURL = home.appendingPathComponent("config.yaml")
        try "aliases:\n  mootx01:\n    note: unrelated\nmcp_servers:\n  mootx01:\n    url: http://stale:1\n"
            .write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.mergeIntoHermesYAML(
            at: configURL, serverName: "mootx01", binaryPath: "", url: "http://new:2")

        let got = try String(contentsOf: configURL, encoding: .utf8)
        #expect(got.contains("aliases:\n  mootx01:\n    note: unrelated"))
        #expect(got.contains("mcp_servers:\n  mootx01:\n    url: http://new:2"))
        #expect(!got.contains("stale"))
    }

    @Test("hermes remove restores byte-identically, dropping a section we created")
    func hermesRemoveRoundTrips() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let configURL = home.appendingPathComponent("config.yaml")

        // Existing section retains other content after our removal.
        let withTime = "model:\n  default: \"x\"\nmcp_servers:\n  time:\n    command: uvx\n"
        try withTime.write(to: configURL, atomically: true, encoding: .utf8)
        try Installer.mergeIntoHermesYAML(at: configURL, serverName: "mootx01", binaryPath: "", url: "http://u")
        try Installer.removeFromHermesYAML(at: configURL, serverName: "mootx01")
        #expect(try String(contentsOf: configURL, encoding: .utf8) == withTime)

        // Section we created (original had only a commented one) is dropped.
        let commentedOnly = "model:\n  default: \"x\"\n\n# mcp_servers:\n#   time:\n#     command: uvx\n"
        try commentedOnly.write(to: configURL, atomically: true, encoding: .utf8)
        try Installer.mergeIntoHermesYAML(at: configURL, serverName: "mootx01", binaryPath: "", url: "http://u")
        try Installer.removeFromHermesYAML(at: configURL, serverName: "mootx01")
        #expect(try String(contentsOf: configURL, encoding: .utf8) == commentedOnly)
    }
}
