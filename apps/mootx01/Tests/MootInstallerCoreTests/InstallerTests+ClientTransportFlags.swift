// InstallerTests+ClientTransportFlags.swift
//
// Installer tests: proxy-bridge, headless-stdio and resident-daemon HTTP client flags.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - Proxy bridge

    @Test("claude-desktop has useProxyBridge true and supportsLocalHTTP false")
    func claudeDesktopProxyBridgeFlags() {
        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        #expect(client.useProxyBridge == true,
                "claude-desktop must use the native proxy subcommand")
        #expect(client.supportsLocalHTTP == false,
                "claude-desktop config schema requires a stdio command entry, not a direct HTTP url")
    }

    @Test("install for non-proxy non-HTTP client produces empty args (regression guard)")
    func installNonProxyNonHTTPClientProducesEmptyArgs() throws {
        // A hypothetical non-HTTP, non-proxy client must still get the bare
        // stdio entry — the useProxyBridge branch must not affect it.
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        // Construct a synthetic non-HTTP, non-proxy MCPClient inline.
        let bareClient = MCPClient(
            id: "bare-stdio",
            displayName: "Bare Stdio Client",
            configPath: "Library/Application Support/TestClient/config.json",
            serverName: MCPClients.serverName,
            supportsLocalHTTP: false,
            useProxyBridge: false
        )
        let binaryPath = "/usr/local/bin/mootx01"

        try Installer.install(
            client: bareClient, binaryPath: binaryPath,
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: URL(fileURLWithPath: "/tmp"),
            local: false
        )

        let configURL = home.appendingPathComponent(bareClient.configPath)
        let obj = try JSONSerialization.jsonObject(with: Data(contentsOf: configURL)) as? [String: Any]
        let entry = (obj?["mcpServers"] as? [String: Any])?[bareClient.serverName] as? [String: Any]
        #expect(entry?["command"] as? String == binaryPath,
                "bare stdio client must still get the command entry")
        let args = entry?["args"] as? [String]
        #expect(args?.isEmpty == true,
                "bare stdio client must get empty args — proxy branch must not affect it")
    }

    // MARK: - isHeadlessStdio

    @Test("isHeadlessStdio is true only when both supportsLocalHTTP and useProxyBridge are false")
    func isHeadlessStdioTruthTable() {
        // Bare stdio client (headless mode): both flags false.
        let headlessClient = MCPClient(
            id: "headless", displayName: "Headless", configPath: "some/config.json",
            serverName: "mootx01",
            supportsLocalHTTP: false, useProxyBridge: false
        )
        #expect(headlessClient.isHeadlessStdio == true,
                "both flags false → headless stdio mode")

        // HTTP-wired client (supportsLocalHTTP: true): not headless.
        let httpClient = MCPClient(
            id: "http-client", displayName: "HTTP Client", configPath: "some/config.json",
            serverName: "mootx01",
            supportsLocalHTTP: true, useProxyBridge: false
        )
        #expect(httpClient.isHeadlessStdio == false,
                "supportsLocalHTTP: true → not headless")

        // Proxy-bridge client (useProxyBridge: true): not headless.
        let proxyClient = MCPClient(
            id: "proxy-client", displayName: "Proxy Client", configPath: "some/config.json",
            serverName: "mootx01",
            supportsLocalHTTP: false, useProxyBridge: true
        )
        #expect(proxyClient.isHeadlessStdio == false,
                "useProxyBridge: true → not headless")
    }

    @Test("HTTP-capable clients are wired to the resident daemon (accepted loopback posture)")
    func supportedClientsUseResidentDaemonHTTP() {
        // The fixed unauthenticated loopback endpoint is the ACCEPTED CE
        // posture:
        // launchd owns the port continuously, SO_REUSEADDR (not
        // REUSEPORT) prevents live theft, and a same-user attacker already
        // reads the estate files directly. Endpoint auth arrives with EE v1.1
        // off-localhost hosting. Do not assert that no client may be wired to direct
        // HTTP: that stdio-only rule was never authorized.
        // claude-desktop is the deliberate exception: no native local-HTTP
        // support, so it rides the proxy bridge (covered by its own test).
        let httpWired = Set(MCPClients.supported.filter(\.supportsLocalHTTP).map(\.id))
        let expected = Set(MCPClients.supported.map(\.id)).subtracting(["claude-desktop"])
        #expect(httpWired == expected,
                "HTTP-capable clients must ride the resident daemon endpoint; got \(httpWired.sorted())")
    }
}
