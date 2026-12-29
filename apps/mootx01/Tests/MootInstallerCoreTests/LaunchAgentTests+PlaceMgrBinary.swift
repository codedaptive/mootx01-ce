// LaunchAgentTests+PlaceMgrBinary.swift
//
// The filesystem behaviour of Installer.placeMgrBinary, on a fresh UUID-named
// temp home per test.
// Part of the LaunchAgentTests suite (described in LaunchAgentTests.swift).

import Foundation
import Testing
@testable import MootInstallerCore

extension LaunchAgentTests {

    // MARK: - placeMgrBinary (filesystem)

    /// No source and nothing already placed → returns nil (caller skips agent).
    @Test func placeMgrBinaryReturnsNilWhenNothingAvailable() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let result = try Installer.placeMgrBinary(sourceMgrPath: nil, homeDirectory: home)
        #expect(result == nil)
    }

    /// A real source binary is copied into place and put onto PATH via the
    /// exec wrapper (a symlinked PATH entry breaks SPM resource-bundle
    /// lookup — see Installer.writePathWrapper).
    @Test func placeMgrBinaryPlacesAndWraps() throws {
        let fm = FileManager.default
        let home = try makeTempHome()
        defer { try? fm.removeItem(at: home) }

        // Fake "moot-mgr" source somewhere outside the install tree.
        let srcDir = home.appendingPathComponent("src", isDirectory: true)
        try fm.createDirectory(at: srcDir, withIntermediateDirectories: true)
        let src = srcDir.appendingPathComponent("moot-mgr")
        try Data("#!/bin/sh\n".utf8).write(to: src)

        let placed = try Installer.placeMgrBinary(sourceMgrPath: src.path, homeDirectory: home)
        let dest = MootPaths.installedMgrBinaryURL(homeDirectory: home)
        let entry = MootPaths.mgrSymlinkURL(homeDirectory: home)

        #expect(placed == dest.path)
        #expect(fm.fileExists(atPath: dest.path))
        #expect(
            (try? fm.destinationOfSymbolicLink(atPath: entry.path)) == nil,
            "PATH entry must be a wrapper script, not a symlink"
        )
        let wrapper = try String(contentsOfFile: entry.path, encoding: .utf8)
        // The wrapper single-quotes the exec target to shell-escape it.
        #expect(
            wrapper.contains("exec '\(dest.path)' \"$@\""),
            "wrapper must exec the placed moot-mgr"
        )

        // Re-running is overwrite-safe (idempotent).
        _ = try Installer.placeMgrBinary(sourceMgrPath: src.path, homeDirectory: home)
    }

    // MARK: - Helpers

    private func makeTempHome() throws -> URL {
        let base = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
            .appendingPathComponent("mgr-test-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: base, withIntermediateDirectories: true)
        return base
    }
}
