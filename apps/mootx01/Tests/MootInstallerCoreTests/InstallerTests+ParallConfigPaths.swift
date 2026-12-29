// InstallerTests+ParallConfigPaths.swift
//
// Installer tests: parallConfigPaths discovery.

import Testing
import Foundation
@testable import MootInstallerCore

extension InstallerTests {

    // MARK: - parallConfigPaths

    @Test("parallConfigPaths returns [] when Parall directory does not exist")
    func parallConfigPathsAbsentParallDir() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        // No ~/Library/Application Support/Parall/ — must return [] without throwing.
        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        let paths = Installer.parallConfigPaths(client: client, homeDirectory: home)
        #expect(paths.isEmpty, "No Parall directory → must return []")
    }

    @Test("parallConfigPaths returns correct URLs for a simulated Parall layout")
    func parallConfigPathsSimulatedLayout() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        let targetFilename = URL(fileURLWithPath: client.configPath).lastPathComponent
        // e.g. "claude_desktop_config.json"

        // Create a Parall root with three instance dirs, two of which have the config file.
        let parallRoot = home.appendingPathComponent("Library/Application Support/Parall")
        let instances = ["claude-a", "claude-c", "gamma"]
        for name in instances {
            let dir = parallRoot.appendingPathComponent(name)
            try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        }
        // Place config files in two of the three instances.
        for name in ["claude-a", "gamma"] {
            let configFile = parallRoot.appendingPathComponent(name)
                .appendingPathComponent(targetFilename)
            try "{}".write(to: configFile, atomically: true, encoding: .utf8)
        }

        let paths = Installer.parallConfigPaths(client: client, homeDirectory: home)
        #expect(paths.count == 2, "Must find exactly the two instances with the config file")
        let foundNames = paths.map { $0.deletingLastPathComponent().lastPathComponent }
        #expect(foundNames.contains("claude-a"))
        #expect(foundNames.contains("gamma"))
        #expect(!foundNames.contains("claude-c"), "Instance without the config file must not be returned")
        // Verify sorted order (alpha: claude-a < gamma).
        #expect(foundNames == foundNames.sorted())
    }

    @Test("parallConfigPaths skips non-directory entries in the Parall root")
    func parallConfigPathsSkipsFiles() throws {
        let home = try makeSandboxHome()
        defer { cleanupSandbox(home) }

        let client = MCPClients.supported.first { $0.id == "claude-desktop" }!
        let targetFilename = URL(fileURLWithPath: client.configPath).lastPathComponent

        let parallRoot = home.appendingPathComponent("Library/Application Support/Parall")
        try FileManager.default.createDirectory(at: parallRoot, withIntermediateDirectories: true)

        // One valid instance directory with config file.
        let instanceDir = parallRoot.appendingPathComponent("claude-a")
        try FileManager.default.createDirectory(at: instanceDir, withIntermediateDirectories: true)
        try "{}".write(to: instanceDir.appendingPathComponent(targetFilename),
                       atomically: true, encoding: .utf8)

        // A plain file in the Parall root (not a directory) — must not be treated as an instance.
        try "not-a-dir".write(to: parallRoot.appendingPathComponent("README.txt"),
                              atomically: true, encoding: .utf8)

        let paths = Installer.parallConfigPaths(client: client, homeDirectory: home)
        #expect(paths.count == 1, "File entries at the Parall root level must not be returned")
        #expect(paths.first?.deletingLastPathComponent().lastPathComponent == "claude-a")
    }
}
