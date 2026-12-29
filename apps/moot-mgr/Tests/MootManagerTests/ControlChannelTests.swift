// ControlChannelTests.swift
//
// Resident-host config resolution for the gated control channel: the HTTP port,
// the control token and the default control socket path resolved from the
// environment and a scratch config file. No socket is opened. The tests that
// drive the real Unix domain socket are in the integration target's
// ControlChannelTests.swift and the ControlChannel*Tests.swift files beside it.

import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport

// MARK: - Resident host config resolution

struct ResidentHostConfigTests {

    // Helper: create a scratch config directory and write `daemon.stats_store`
    // into its config.json so the test controls the resolved store path without
    // touching the developer's real configuration file. No env override exists
    // for the store path. The governing rules are R6 and W-6, both in
    // docs/reference/MOOT_MGR_SPEC.md.
    private func scratchConfigDir(storePath: String) throws -> URL {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-mgr-cht-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        // Write a valid config.json with daemon.stats_store set to storePath.
        // Using JSONSerialization avoids manual escaping of the path string.
        let dict: [String: Any] = ["daemon": ["stats_store": storePath]]
        let data = try JSONSerialization.data(withJSONObject: dict, options: [.sortedKeys])
        try data.write(to: dir.appendingPathComponent("config.json"))
        return dir
    }

    @Test("fromEnvironment resolves port, token, and a default socket beside the store")
    func envResolution() throws {
        let customStore = "/tmp/x/stats.sqlite"
        let configDir = try scratchConfigDir(storePath: customStore)
        let env = [
            ResidentHostConfig.httpPortEnvKey: "9099",
            ResidentHostConfig.controlTokenEnvKey: controlChannelTestToken,
        ]
        let cfg = ResidentHostConfig.fromEnvironment(env, configurationDirectory: configDir)
        #expect(cfg.httpPort == 9099)
        #expect(cfg.controlToken == controlChannelTestToken)
        // Default control socket sits beside the store file.
        #expect(cfg.controlSocketPath == "/tmp/x/control.sock")
        #expect(cfg.manager.storeURL.path == customStore)
    }

    @Test("fromEnvironment defaults the HTTP port and empty token when absent")
    func envDefaults() throws {
        let customStore = "/tmp/y/stats.sqlite"
        let configDir = try scratchConfigDir(storePath: customStore)
        let cfg = ResidentHostConfig.fromEnvironment([:], configurationDirectory: configDir)
        #expect(cfg.httpPort == ResidentHostConfig.defaultHTTPPort)
        #expect(cfg.controlToken == "")   // no default token → HTTP control disabled
    }
}
