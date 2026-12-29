// InstallerTests+SiblingSymlinks.swift
//
// Installer tests: the proxy and botLink sibling symlinks placeBinary creates.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    @Test("config command is the ABSOLUTE proxy-symlink path, not the source path")
    func configCommandUsesPlacedPath() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        // Simulate the InstallCommand flow: place, then write configs with
        // the placed path. The source lives somewhere unrelated (a CWD/dev
        // dir stand-in); the config must NOT reference it.
        let source = try makeFakeBinary()
        defer { try? FileManager.default.removeItem(at: source) }
        let placed = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

        // Claude Desktop is the proxy-bridge client: command is the absolute proxy
        // symlink path (mootx01-proxy, same directory as placed binary). HTTP clients
        // carry a url instead — see installCreatesConfig / claudeDesktopStaysStdio.
        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        try Installer.install(
            client: client, binaryPath: placed,
            daemonURL: MootPaths.residentEndpointURL,
            homeDirectory: home, workingDirectory: URL(fileURLWithPath: "/tmp"), local: false
        )

        let configURL = home.appendingPathComponent(client.configPath)
        let data = try Data(contentsOf: configURL)
        let obj = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let servers = obj?["mcpServers"] as? [String: Any]
        let entry = servers?[client.serverName] as? [String: Any]
        let command = entry?["command"] as? String

        // Proxy-bridge clients use the bare proxy symlink as command — argv0 dispatch
        // routes "mootx01-proxy" to the proxy subcommand automatically.
        #expect(command == home.appendingPathComponent(".mootx01/bin/mootx01-proxy").path,
                "config command must be the absolute mootx01-proxy symlink path")
        #expect(command?.hasPrefix("/") == true, "config command must be absolute")
        #expect(command != source.path, "config command must not be the source/CWD path")
        #expect(command?.hasPrefix("./") == false, "config command must not be relative")
        // Proxy bridge: no args needed — ArgvDispatch handles routing via argv0.
        #expect(entry?["args"] == nil,
                "claude-desktop proxy entry must not carry an explicit args array")
    }

    @Test("placeBinary re-run recreates the proxy symlink (idempotent)")
    func placeBinaryProxySymlinkIsIdempotent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let source = try makeFakeBinary()
        defer { try? FileManager.default.removeItem(at: source) }
        _ = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home, force: true)
        // Second call must not throw — idempotent.
        _ = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home, force: true)

        let proxyURL = MootPaths.proxySymlinkURL(homeDirectory: home)
        let dest = try? FileManager.default.destinationOfSymbolicLink(atPath: proxyURL.path)
        #expect(dest == "mootx01", "proxy symlink must survive re-install")
    }

    @Test("placeBinary creates BOTH sibling symlinks: mootx01-proxy and mootx01-botLink (BL-1)")
    func placeBinaryCreatesBotLinkSymlink() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let source = try makeFakeBinary()
        defer { try? FileManager.default.removeItem(at: source) }
        _ = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home)

        let botLinkURL = MootPaths.botLinkSymlinkURL(homeDirectory: home)
        #expect(botLinkURL.lastPathComponent == ArgvDispatch.botLinkInvocationName,
                "the symlink name must match the argv0 dispatch constant exactly (capital L)")
        let dest = try? FileManager.default.destinationOfSymbolicLink(atPath: botLinkURL.path)
        #expect(dest == "mootx01",
                "botLink symlink must be a relative symlink pointing at 'mootx01', like the proxy sibling")

        // Both siblings coexist in the same install directory.
        let proxyDest = try? FileManager.default.destinationOfSymbolicLink(
            atPath: MootPaths.proxySymlinkURL(homeDirectory: home).path)
        #expect(proxyDest == "mootx01")
    }

    @Test("placeBinary re-run recreates the botLink symlink (idempotent)")
    func placeBinaryBotLinkSymlinkIsIdempotent() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let source = try makeFakeBinary()
        defer { try? FileManager.default.removeItem(at: source) }
        _ = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home, force: true)
        _ = try Installer.placeBinary(sourcePath: source.path, homeDirectory: home, force: true)

        let botLinkURL = MootPaths.botLinkSymlinkURL(homeDirectory: home)
        let dest = try? FileManager.default.destinationOfSymbolicLink(atPath: botLinkURL.path)
        #expect(dest == "mootx01", "botLink symlink must survive re-install")
    }
}
