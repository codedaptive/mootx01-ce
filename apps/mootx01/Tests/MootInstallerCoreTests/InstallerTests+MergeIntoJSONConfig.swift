// InstallerTests+MergeIntoJSONConfig.swift
//
// One behaviour's tests (mergeIntoJSONConfig), kept together under the small-files test rule.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - mergeIntoJSONConfig

    @Test("mergeIntoJSONConfig writes proxy-symlink bare-command entry for useProxyBridge client")
    func mergeIntoJSONConfigProxyBridge() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        let binaryPath = "/usr/local/bin/mootx01"
        // Proxy symlink is in the same directory as the binary.
        let proxyPath = "/usr/local/bin/mootx01-proxy"
        let daemonURL = MootPaths.residentEndpointURL

        let configURL = home.appendingPathComponent("test-config.json")
        try Installer.mergeIntoJSONConfig(
            at: configURL, client: client, binaryPath: binaryPath, daemonURL: daemonURL
        )

        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: configURL)) as? [String: Any]
        let entry = (obj?["mcpServers"] as? [String: Any])?[client.serverName] as? [String: Any]
        // Proxy-bridge clients use the bare proxy symlink — argv0 dispatch routes
        // "mootx01-proxy" to the proxy subcommand, so no args array is needed.
        #expect(entry?["command"] as? String == proxyPath,
                "proxy-bridge entry must use the mootx01-proxy symlink as bare command")
        #expect(entry?["args"] == nil,
                "proxy-bridge entry must not carry an explicit args array")
        #expect(entry?["url"] == nil, "proxy-bridge entry must not have a url field")
    }

    @Test("mergeIntoJSONConfig writes resident-daemon url entry for default supported client")
    func mergeIntoJSONConfigDefaultCommand() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        let configURL = home.appendingPathComponent("test-config.json")
        try Installer.mergeIntoJSONConfig(
            at: configURL, client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL
        )

        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: configURL)) as? [String: Any]
        let entry = (obj?["mcpServers"] as? [String: Any])?[client.serverName] as? [String: Any]
        // Accepted loopback posture: HTTP-capable clients target
        // the resident daemon endpoint, not a per-call stdio spawn.
        #expect(entry?["url"] as? String == MootPaths.residentEndpointURL)
        #expect(entry?["command"] == nil, "HTTP-wired entry carries no command")
    }

    @Test("mergeIntoJSONConfig writes explicit serve stdio entry when direct mode is requested")
    func mergeIntoJSONConfigDirectStdio() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-code" }!
        let configURL = home.appendingPathComponent("test-config.json")
        try Installer.mergeIntoJSONConfig(
            at: configURL,
            client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            directStdio: true,
            vaultOff: true
        )

        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: configURL)) as? [String: Any]
        let entry = (obj?["mcpServers"] as? [String: Any])?[client.serverName] as? [String: Any]
        #expect(entry?["command"] as? String == "/usr/local/bin/mootx01")
        #expect(entry?["args"] as? [String] == ["serve"])
        #expect((entry?["env"] as? [String: String])?["MOOTX01_VAULT"] == "0")
        #expect((entry?["env"] as? [String: String])?["MOOTX01_HTTP_PORT"] == "")
        #expect(entry?["url"] == nil, "direct stdio entry must not retain a daemon URL")
    }

    @Test("mergeIntoJSONConfig uses OpenCode's local command-vector schema in direct mode")
    func mergeIntoJSONConfigOpenCodeDirectStdio() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "opencode" }!
        let configURL = home.appendingPathComponent("opencode.json")
        try Installer.mergeIntoJSONConfig(
            at: configURL,
            client: client,
            binaryPath: "/usr/local/bin/mootx01",
            daemonURL: MootPaths.residentEndpointURL,
            directStdio: true,
            vaultOff: true
        )

        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: configURL)) as? [String: Any]
        let entry = (obj?["mcp"] as? [String: Any])?[client.serverName] as? [String: Any]
        #expect(entry?["type"] as? String == "local")
        #expect(entry?["command"] as? [String] == ["/usr/local/bin/mootx01", "serve"])
        #expect((entry?["environment"] as? [String: String])?["MOOTX01_VAULT"] == "0")
        #expect((entry?["environment"] as? [String: String])?["MOOTX01_HTTP_PORT"] == "")
        #expect(entry?["url"] == nil)
    }

    @Test("mergeIntoJSONConfig is idempotent: second call produces identical file content")
    func mergeIntoJSONConfigIdempotent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        let configURL = home.appendingPathComponent("test-config.json")
        let binaryPath = "/usr/local/bin/mootx01"

        try Installer.mergeIntoJSONConfig(
            at: configURL, client: client, binaryPath: binaryPath,
            daemonURL: MootPaths.residentEndpointURL
        )
        let firstContent = try Data(contentsOf: configURL)

        try Installer.mergeIntoJSONConfig(
            at: configURL, client: client, binaryPath: binaryPath,
            daemonURL: MootPaths.residentEndpointURL
        )
        let secondContent = try Data(contentsOf: configURL)

        #expect(firstContent == secondContent,
                "mergeIntoJSONConfig must be idempotent: second call must not change the file")
    }

    @Test("mergeIntoJSONConfig merges without losing other mcpServers entries")
    func mergeIntoJSONConfigPreservesOtherEntries() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        let configURL = home.appendingPathComponent("test-config.json")

        // Pre-populate with a different server entry.
        let pre: [String: Any] = ["mcpServers": ["other": ["command": "/other/bin"]]]
        try JSONSerialization.data(withJSONObject: pre, options: .prettyPrinted)
            .write(to: configURL, options: .atomic)

        try Installer.mergeIntoJSONConfig(
            at: configURL, client: client,
            binaryPath: "/bin/mootx01", daemonURL: MootPaths.residentEndpointURL
        )

        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: configURL)) as? [String: Any]
        let servers = obj?["mcpServers"] as? [String: Any]
        #expect(servers?["other"] != nil, "Pre-existing server entry must be preserved")
        #expect(servers?[client.serverName] != nil, "mootx01 entry must be present")
    }

    @Test("mergeIntoJSONConfig refuses to overwrite an existing non-JSON config")
    func mergeIntoJSONConfigRefusesNonJSON() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        let configURL = home.appendingPathComponent("test-config.json")
        // A non-JSON body must never be silently wiped.
        let original = "this is not json\nkeep me\n"
        try original.write(to: configURL, atomically: true, encoding: .utf8)

        #expect(throws: InstallerError.self) {
            try Installer.mergeIntoJSONConfig(
                at: configURL, client: client,
                binaryPath: "/bin/mootx01", daemonURL: MootPaths.residentEndpointURL
            )
        }
        // The original content must be untouched — no clobber.
        let after = try String(contentsOf: configURL, encoding: .utf8)
        #expect(after == original, "A non-JSON config must be left exactly as found")
    }
}
