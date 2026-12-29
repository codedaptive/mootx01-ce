// Core09UninstallReportTests.swift
//
// Tests for LAUNCHD + RESIDENT-SERVICE LIFECYCLE — installer side
// (the CORE-09 suites; their shared temp-home helper is in Core09InstallerTestsSupport.swift).
//
// Coverage:
//   • reportUninstallPreservation — retained-vs-removed for config vs estate
//
// All tests are pure filesystem tests (no launchctl). Each test uses a
// UUID-named temp home so swift-testing parallel execution is safe.

import Foundation
import Testing
@testable import MootInstallerCore

// MARK: - reportUninstallPreservation

@Suite("CORE-09: reportUninstallPreservation — retained vs removed")
struct Core09UninstallReportTests {

    @Test("both absent when nothing is installed and no estate exists")
    func bothAbsent() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let dataDir = home.appendingPathComponent(
            "Library/Application Support/com.mootx01.ce", isDirectory: true
        )
        let report = LaunchAgent.reportUninstallPreservation(
            homeDirectory: home,
            estateDatabaseURL: dataDir.appendingPathComponent("estate.sqlite", isDirectory: false)
        )
        #expect(report.daemonConfiguration == .absent)
        #expect(report.estateData == .absent)
    }

    @Test("daemon config retained when bundle is present (plist only)")
    func configRetainedWhenPlistPresent() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }

        // Create a plist to simulate an installed (but not-yet-removed) state.
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: plistURL.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        try "plist".write(to: plistURL, atomically: true, encoding: .utf8)

        let dataDir = home.appendingPathComponent(
            "Library/Application Support/com.mootx01.ce", isDirectory: true
        )
        let report = LaunchAgent.reportUninstallPreservation(
            homeDirectory: home,
            estateDatabaseURL: dataDir.appendingPathComponent("estate.sqlite", isDirectory: false)
        )
        // Plist is an owned artifact: configuration class is retained.
        #expect(report.daemonConfiguration == .retained)
        // No estate file was created.
        #expect(report.estateData == .absent)
    }

    @Test("estate data retained when estate.sqlite exists, config absent after removal")
    func estateRetainedAfterConfigRemoval() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }

        // Set up the estate database.
        let dataDir = home.appendingPathComponent(
            "Library/Application Support/com.mootx01.ce", isDirectory: true
        )
        try FileManager.default.createDirectory(at: dataDir, withIntermediateDirectories: true)
        let estateFile = dataDir.appendingPathComponent("estate.sqlite", isDirectory: false)
        try Data("fake estate".utf8).write(to: estateFile)

        // No plist or bundle present (simulates post-config-removal state).
        let report = LaunchAgent.reportUninstallPreservation(
            homeDirectory: home,
            estateDatabaseURL: dataDir.appendingPathComponent("estate.sqlite", isDirectory: false)
        )
        #expect(report.daemonConfiguration == .absent,
                "config should be absent after plist/bundle removal")
        // Estate data must be retained (user data, never touched by uninstall).
        #expect(report.estateData == .retained,
                "estate.sqlite must show as retained — it belongs to the user")
    }

    @Test("estate.sqlite-wal sidecar alone counts as estate data present")
    func walSidecarCountsAsEstate() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let dataDir = home.appendingPathComponent(
            "Library/Application Support/com.mootx01.ce", isDirectory: true
        )
        try FileManager.default.createDirectory(at: dataDir, withIntermediateDirectories: true)
        // Only the WAL sidecar, not the main database.
        let walFile = dataDir.appendingPathComponent("estate.sqlite-wal", isDirectory: false)
        try Data("wal".utf8).write(to: walFile)
        let report = LaunchAgent.reportUninstallPreservation(
            homeDirectory: home,
            estateDatabaseURL: dataDir.appendingPathComponent("estate.sqlite", isDirectory: false)
        )
        #expect(report.estateData == .retained,
                "a WAL sidecar alone is enough to count as estate data present")
    }

}
