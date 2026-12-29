// StatsStorePathTests.swift
//
// Wiring tests for AriaResident.statsStorePath, proving the configurationDirectory
// seam routes through Settings.load (key-set and key-absent). The tests use a
// scratch directory so no real config.json is read.

import Testing
import Foundation
@testable import AriaResident

// MARK: - statsStorePath helpers

private func makeScratchDir(label: String = "") throws -> URL {
    let dir = ScratchDirectory.active
        .appendingPathComponent("com.mootx01.statstest-\(label)\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    return dir
}

private func writeConfig(_ json: String, to dir: URL) throws {
    let url = dir.appendingPathComponent("config.json")
    try json.data(using: .utf8)!.write(to: url)
}

// MARK: - statsStorePath

@Suite("AriaResident.statsStorePath", .scratchDirectory)
struct StatsStorePathTests {

    @Test("useDefault=false returns nil (stdio opt-in)")
    func noDefaultReturnsNil() throws {
        let scratch = try makeScratchDir(label: "nil-")
        let result = AriaResident.statsStorePath(useDefault: false, configurationDirectory: scratch)
        #expect(result == nil, "stdio mode must return nil")
    }

    @Test("useDefault=true with no config key returns the computed default")
    func useDefaultReturnsDefaultPath() throws {
        // Use a scratch dir with no config.json so we exercise the fallback path
        // without reading the developer's real configuration file.
        let scratch = try makeScratchDir(label: "default-")
        let result = AriaResident.statsStorePath(useDefault: true, configurationDirectory: scratch)
        #expect(result != nil,
                "resident default path must be non-nil when useDefault=true")
        #expect(result?.hasSuffix("moot-mgr/stats.sqlite") == true,
                "resident default path must end with moot-mgr/stats.sqlite, got: \(result ?? "nil")")
    }

    // MARK: Wiring tests — configurationDirectory seam proves the reader honours the setting

    /// Wiring test (key set): statsStorePath with a scratch config dir that has
    /// `daemon.stats_store` set returns that configured path. Deleting the
    /// Settings.load call in statsStorePath makes this test red.
    @Test("wiring: key set in scratch config dir → statsStorePath returns it")
    func wiring_keySet_returnsConfiguredPath() throws {
        let scratch = try makeScratchDir(label: "wiring-set-")
        let customPath = scratch.appendingPathComponent("custom-stats.sqlite").path
        try writeConfig(#"{"daemon":{"stats_store":"\#(customPath)"}}"#, to: scratch)
        let result = AriaResident.statsStorePath(useDefault: true, configurationDirectory: scratch)
        #expect(result == customPath,
                "statsStorePath must return daemon.stats_store from config.json; got \(result ?? "nil")")
    }

    /// Wiring test (key absent): statsStorePath with a scratch config dir that has
    /// no key falls back to the computed default under that dir.
    @Test("wiring: key absent in scratch config dir → statsStorePath returns computed default")
    func wiring_keyAbsent_returnsComputedDefault() throws {
        let scratch = try makeScratchDir(label: "wiring-absent-")
        // No config.json written — key is absent.
        let result = AriaResident.statsStorePath(useDefault: true, configurationDirectory: scratch)
        let expected = scratch.appendingPathComponent("moot-mgr/stats.sqlite").path
        #expect(result == expected,
                "statsStorePath must fall back to <configDir>/moot-mgr/stats.sqlite; got \(result ?? "nil")")
    }
}
