// ReleaseDownloaderTests+ZipSlip.swift
//
// Zip-slip path safety: unsafeMemberReason and validateTarballMembers.

import Foundation
import Testing
import Mootx01TestSupport
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
@testable import MootInstallerCore

extension ReleaseDownloaderTests {
    // MARK: unsafeMemberReason — zip-slip path safety predicate

    /// Absolute paths (starting with /) in a tar archive member allow overwriting
    /// files outside the extraction root. ReleaseDownloader must reject them.
    @Test func unsafeMemberReasonRejectsAbsolutePaths() {
        #expect(ReleaseDownloader.unsafeMemberReason("/etc/passwd") != nil,
            "Absolute Unix path must be rejected")
        #expect(ReleaseDownloader.unsafeMemberReason("/absolute/deep/path") != nil,
            "Deep absolute path must be rejected")
    }

    /// A member path containing `..` at any depth allows escaping the extraction
    /// root (zip-slip). ReleaseDownloader must reject all such paths.
    @Test func unsafeMemberReasonRejectsTraversalComponents() {
        #expect(ReleaseDownloader.unsafeMemberReason("../etc/passwd") != nil,
            "Leading .. component must be rejected")
        #expect(ReleaseDownloader.unsafeMemberReason("subdir/../../etc/passwd") != nil,
            "Deep .. traversal must be rejected")
        #expect(ReleaseDownloader.unsafeMemberReason("a/b/../../../etc/evil") != nil,
            "Multi-hop traversal must be rejected")
    }

    /// Normal relative paths (plain filenames and subdirectories) must be accepted.
    @Test func unsafeMemberReasonAcceptsSafePaths() {
        #expect(ReleaseDownloader.unsafeMemberReason("mootx01") == nil,
            "Bare filename must be accepted")
        #expect(ReleaseDownloader.unsafeMemberReason("moot-mgr") == nil,
            "Bare filename with hyphen must be accepted")
        #expect(ReleaseDownloader.unsafeMemberReason("data/subdir/file.txt") == nil,
            "Normal subdirectory path must be accepted")
        // A filename that begins with ".." as characters (but is not the parent-dir
        // component) must be accepted — e.g. "..dotfile" is a valid relative name.
        #expect(ReleaseDownloader.unsafeMemberReason("..dotfile") == nil,
            "Filename starting with '..' but not a traversal component must be accepted")
    }

    /// Windows absolute-path forms that a leading-/ check alone would miss.
    /// All must be rejected regardless of the host OS this validator runs on.
    @Test func unsafeMemberReasonRejectsWindowsAbsolutePaths() {
        // Drive-letter with backslash (C:\path) — standard Windows absolute.
        #expect(ReleaseDownloader.unsafeMemberReason("C:\\evil") != nil,
            "C:\\evil (drive + backslash) must be rejected")
        // Drive-letter with forward slash (C:/path) — missed by a leading-/ check.
        #expect(ReleaseDownloader.unsafeMemberReason("C:/evil") != nil,
            "C:/evil (drive + forward slash) must be rejected")
        // Drive-relative path without separator (C:relative) — resolves relative to
        // the current directory of drive C; still unsafe.
        #expect(ReleaseDownloader.unsafeMemberReason("C:relative") != nil,
            "C:relative (drive-relative, no separator) must be rejected")
        // Leading backslash — rooted to the current drive (\path).
        #expect(ReleaseDownloader.unsafeMemberReason("\\evil") != nil,
            "\\evil (leading backslash) must be rejected")
        // UNC path (\\server\share\...) — leading \\ caught by leading \.
        #expect(ReleaseDownloader.unsafeMemberReason("\\\\srv\\share\\evil") != nil,
            "\\\\srv\\share\\evil (UNC path) must be rejected")
        // Windows-style .. traversal with backslash separator — must be caught
        // on macOS/Linux where NSString.pathComponents splits on / only.
        #expect(ReleaseDownloader.unsafeMemberReason("..\\..\\evil") != nil,
            "..\\..\\evil (backslash traversal) must be rejected")
        #expect(ReleaseDownloader.unsafeMemberReason("a\\..\\..\\evil") != nil,
            "a\\..\\..\\evil (nested backslash traversal) must be rejected")
    }

    // MARK: validateTarballMembers — zip-slip

    /// Verify that validateTarballMembers rejects a tarball containing an
    /// absolute-path member (zip-slip). Uses a small archive so the test is
    /// fast; correctness of unsafeMemberReason is covered separately.
    @Test func validateTarballMembersRejectsZipSlipArchive() throws {
        // Build a .tar.gz with one absolute-path entry using the POSIX
        // --absolute-names flag so bsdtar writes the / prefix verbatim.
        let tmpDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-zipslip-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: tmpDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmpDir) }

        // Write a real file at a known absolute path inside tmp, then bundle
        // it with --absolute-names so the archive member carries the full path.
        let victimFile = tmpDir.appendingPathComponent("safe_file.txt")
        try Data("hello".utf8).write(to: victimFile)

        let maliciousTarball = tmpDir.appendingPathComponent("malicious.tar.gz")
        let pack = Process()
        pack.executableURL = URL(fileURLWithPath: "/usr/bin/tar")
        // -P (--absolute-paths in bsdtar) preserves the leading / in the archive
        // member name. macOS ships bsdtar; GNU tar uses --absolute-names instead.
        pack.arguments = ["-czPf", maliciousTarball.path, victimFile.path]
        pack.standardError = Pipe()
        try pack.run()
        pack.waitForExitByPollingIsRunning()
        guard pack.terminationStatus == 0 else {
            Issue.record("Test setup: tar -czf --absolute-names exited \(pack.terminationStatus) — cannot continue")
            return
        }

        do {
            try ReleaseDownloader.validateTarballMembers(tarballURL: maliciousTarball)
            Issue.record("Expected UpgradeError.extractionFailed for zip-slip archive — no throw")
        } catch let e as UpgradeError {
            if case .extractionFailed = e { /* expected */ } else {
                Issue.record("Wrong UpgradeError case: \(e)")
            }
        }
    }
}
