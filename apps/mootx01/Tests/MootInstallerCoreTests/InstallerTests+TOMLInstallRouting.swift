// InstallerTests+TOMLInstallRouting.swift
//
// Installer tests: Codex and Grok entries route to the TOML writer; Codex TOML uninstall.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    @Test("install routes the Codex entry (.toml) to the TOML writer, not JSON")
    func installRoutesCodexToTOML() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "codex" }!
        try Installer.install(
            client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home,
            workingDirectory: home,
            local: false
        )

        let configURL = home.appendingPathComponent(".codex/config.toml")
        let text = try String(contentsOf: configURL, encoding: .utf8)
        #expect(text.first != "{", "Codex config must be TOML, not JSON")
        #expect(text.contains("[mcp_servers.mootx01]"), "Codex config must carry the TOML server table")
    }

    @Test("install routes the Grok CLI entry (.toml) to the TOML writer, not JSON")
    func installRoutesGrokToTOML() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "grok" }!
        try Installer.install(
            client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home,
            workingDirectory: home,
            local: false
        )

        let configURL = home.appendingPathComponent(".grok/config.toml")
        let text = try String(contentsOf: configURL, encoding: .utf8)
        #expect(text.first != "{", "Grok CLI config must be TOML, not JSON")
        #expect(text.contains("[mcp_servers.mootx01]"), "Grok CLI config must carry the TOML server table")
        #expect(text.contains("url = \"\(MootPaths.residentEndpointURL)\""),
                "Grok CLI url entry must target the resident daemon")
    }

    // MARK: - Codex TOML uninstall

    @Test("codex TOML uninstall removes the table and restores byte-identically")
    func codexTOMLUninstallRoundTrip() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }
        let client = MCPClients.supported.first { $0.id == "codex" }!
        let configURL = home.appendingPathComponent(client.configPath)
        try FileManager.default.createDirectory(
            at: configURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        let original = "model = \"gpt-x\"\n\n[plugins.\"browser@x\"]\nenabled = true\n"
        try original.write(to: configURL, atomically: true, encoding: .utf8)

        try Installer.install(
            client: client, binaryPath: "/b", daemonURL: "http://127.0.0.1:4242",
            homeDirectory: home, workingDirectory: home, local: false)
        let wiredText = try String(contentsOf: configURL, encoding: .utf8)
        #expect(wiredText.contains("[mcp_servers.mootx01]"))
        #expect(client.wired(homeDirectory: home))

        try Installer.uninstall(
            client: client, homeDirectory: home, workingDirectory: home, local: false)
        let restored = try String(contentsOf: configURL, encoding: .utf8)
        #expect(restored == original)
        #expect(!client.wired(homeDirectory: home))
    }
}
