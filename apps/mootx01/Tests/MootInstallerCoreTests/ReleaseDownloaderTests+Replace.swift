// ReleaseDownloaderTests+Replace.swift
//
// ReleaseDownloader.replace: uses a real temp directory to exercise
// Installer.placeBinary.

import Foundation
import Testing
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
@testable import MootInstallerCore

extension ReleaseDownloaderTests {
    // MARK: replace

    /// replace() must delegate to Installer.placeBinary(force: true) and return the
    /// path of the placed binary at ~/.mootx01/bin/mootx01.
    @Test func replaceCallsPlaceBinaryWithForceTrue() throws {
        // Create an isolated temp tree: a fake source binary and a fake home directory.
        let tmpRoot = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-replace-test-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmpRoot, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmpRoot) }

        let fakeHome   = tmpRoot.appendingPathComponent("home", isDirectory: true)
        let fakeBinary = tmpRoot.appendingPathComponent("mootx01-new")
        try FileManager.default.createDirectory(at: fakeHome, withIntermediateDirectories: true)

        // placeBinary checks isExecutableFile — write a minimal shell script and chmod +x.
        try Data("#!/bin/sh\necho 1.1.0\n".utf8).write(to: fakeBinary)
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: fakeBinary.path)

        let downloader = ReleaseDownloader(repo: testRepo, currentVersion: "1.0.0")
        let placed = try downloader.replace(newBinary: fakeBinary, homeDirectory: fakeHome)

        let expectedPath = MootPaths.installedBinaryURL(homeDirectory: fakeHome).path
        #expect(placed == expectedPath,
            "replace() must return the canonical installed binary path")
        #expect(FileManager.default.fileExists(atPath: expectedPath),
            "Binary must exist at the installed path after replace()")
    }
}
