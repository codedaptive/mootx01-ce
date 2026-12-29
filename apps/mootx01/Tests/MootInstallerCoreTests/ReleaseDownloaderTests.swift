// ReleaseDownloaderTests.swift
//
// Unit tests for ReleaseDownloader. All network calls are stubbed via the
// internal fetchData closure initializer — no real network access is made.
// The replace() test uses a real temp directory to exercise Installer.placeBinary.

import Foundation
import Testing
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
@testable import MootInstallerCore

// MARK: - Tests

@Suite("ReleaseDownloader")
struct ReleaseDownloaderTests {

    let testRepo = "codedaptive/mootx01-ce"
    let apiURL   = "https://api.github.com/repos/codedaptive/mootx01-ce/releases/latest"

    // The test groups live in ReleaseDownloaderTests+<behaviour>.swift beside this file.

    /// Deletes every download directory that download() created for one
    /// tarball. download() leaves its isolated temp directory behind on every
    /// path, success or throw, so each test registers this in a defer keyed by
    /// its tarball name. That name carries the test's unique tag, so the match
    /// cannot reach another test's directory.
    func removeDownloadDirectories(forTarball tarballName: String) {
        let tmpRoot = FileManager.default.temporaryDirectory
        guard let entries = try? FileManager.default.contentsOfDirectory(atPath: tmpRoot.path)
        else { return }
        for entry in entries where entry.hasPrefix("mootx01-upgrade-") {
            let dir = tmpRoot.appendingPathComponent(entry, isDirectory: true)
            guard FileManager.default.fileExists(atPath: dir.appendingPathComponent(tarballName).path)
            else { continue }
            try? FileManager.default.removeItem(at: dir)
        }
    }
}
