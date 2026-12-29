// ReleaseDownloaderLargeArchiveTests.swift
//
// ReleaseDownloader.validateTarballMembers returns, without deadlocking, on an
// archive whose `tar -tf` listing is larger than the OS pipe buffer. An
// integration test: it writes 3,000 real files to disk, packs them with
// /usr/bin/tar, and validateTarballMembers runs /usr/bin/tar to list them.

import Foundation
import Testing
@testable import MootInstallerCore
import Mootx01TestSupport

@Suite("ReleaseDownloader: tarball member listing larger than the pipe buffer")
struct ReleaseDownloaderLargeArchiveTests {
    /// Verify that validateTarballMembers returns without deadlocking when the
    /// tar -tf listing exceeds the OS pipe buffer (~64 KiB). It drains both
    /// stdout and stderr concurrently before the wait for exit; without it, this
    /// test would block until the timeLimit fires (manifesting as a test failure
    /// rather than hanging CI indefinitely).
    ///
    /// Member count and name length: 3000 members × ~25 bytes/line
    /// (./safe_member_NNNNNN.dat\n) ≈ 75 KB — above 64 KiB, the largest pipe
    /// buffer macOS or Linux gives by default.
    ///
    /// validateTarballMembers is a public static, so this test calls it
    /// directly, avoiding the overhead of synthesising a full GitHub download
    /// fixture (checksums.txt, network stub, platform detection).
    // The time limit is a hang guard, not a measure: a pipe-buffer deadlock
    // never returns, so any finite limit catches it. Five minutes is sized for
    // a loaded G7 run: this test has passed in 1.6 s and 10.1 s on G7 and
    // once ran past a one-minute limit.
    @Test(.timeLimit(.minutes(5)))
    func validateTarballMembersCompletesOnLargeArchive() throws {
        let tmpDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-pipe-stress-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmpDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmpDir) }

        // Create member files in a subdirectory so the tarball is created with
        // -C contentDir, producing listing lines like ./safe_member_000000.dat
        let contentDir = tmpDir.appendingPathComponent("members", isDirectory: true)
        try FileManager.default.createDirectory(at: contentDir, withIntermediateDirectories: true)
        for i in 0..<3000 {
            let name = String(format: "safe_member_%06d.dat", i)
            FileManager.default.createFile(
                atPath: contentDir.appendingPathComponent(name).path,
                contents: nil)
        }

        // Pack into .tar.gz using macOS bsdtar.
        let tarball = tmpDir.appendingPathComponent("stress.tar.gz")
        let pack = Process()
        pack.executableURL = URL(fileURLWithPath: "/usr/bin/tar")
        pack.arguments = ["-czf", tarball.path, "-C", contentDir.path, "."]
        pack.standardError = Pipe()  // suppress tar noise from test output
        try pack.run()
        pack.waitForExitByPollingIsRunning()
        guard pack.terminationStatus == 0 else {
            Issue.record("Test setup: tar -czf exited \(pack.terminationStatus) — cannot continue")
            return
        }

        // All members are safe relative paths; validateTarballMembers must
        // return normally. A pipe-buffer deadlock regression would block here
        // until the timeLimit fires, manifesting as a test failure.
        try ReleaseDownloader.validateTarballMembers(tarballURL: tarball)
    }
}
