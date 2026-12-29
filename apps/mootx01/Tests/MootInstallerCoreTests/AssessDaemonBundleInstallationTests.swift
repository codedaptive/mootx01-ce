// AssessDaemonBundleInstallationTests.swift
//
// Tests for LAUNCHD + RESIDENT-SERVICE LIFECYCLE — installer side
// (the CORE-09 suites; their shared temp-home helper is in Core09InstallerTestsSupport.swift).
//
// Coverage:
//   • assessDaemonBundleInstallation — typed blocked state for every failure
//     mode (missing plist, content mismatch, missing executable, not-executable)
//
// All tests are pure filesystem tests (no launchctl). Each test uses a
// UUID-named temp home so swift-testing parallel execution is safe.

import Foundation
import Testing
@testable import MootInstallerCore

// MARK: - assessDaemonBundleInstallation (typed blocked state)

@Suite("CORE-09: assessDaemonBundleInstallation — typed blocked state")
struct AssessDaemonBundleInstallationTests {

    @Test("no plist at all → blocked(.missingPlist)")
    func missingPlist() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let result = LaunchAgent.assessDaemonBundleInstallation(homeDirectory: home)
        #expect(result == .blocked(reason: .missingPlist),
                "absent plist must produce a typed missingPlist block, got \(result)")
    }

    @Test("disabled plist (RunAtLoad=false) → blocked(.plistContentMismatch)")
    func disabledPlistMismatch() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }

        // Write the DISABLED plist — it does not match the enabled generator.
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: plistURL.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        let disabled = LaunchAgent.makeDaemonBundlePlist(homeDirectory: home)
        try disabled.write(to: plistURL, atomically: true, encoding: .utf8)

        let result = LaunchAgent.assessDaemonBundleInstallation(homeDirectory: home)
        #expect(result == .blocked(reason: .plistContentMismatch),
                "disabled plist must produce plistContentMismatch, got \(result)")
    }

    @Test("correct plist but executable absent → blocked(.missingExecutable)")
    func missingExecutable() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }

        // Write the ENABLED plist — content is correct.
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: plistURL.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        let enabled = LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: home)
        try enabled.write(to: plistURL, atomically: true, encoding: .utf8)
        // Do NOT create the executable.

        let result = LaunchAgent.assessDaemonBundleInstallation(homeDirectory: home)
        #expect(result == .blocked(reason: .missingExecutable),
                "absent executable must produce missingExecutable, got \(result)")
    }

    @Test("correct plist + non-executable file → blocked(.executableNotExecutable)")
    func executableNotExecutable() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }

        // Write the enabled plist.
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: plistURL.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        let enabled = LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: home)
        try enabled.write(to: plistURL, atomically: true, encoding: .utf8)

        // Create the executable path as a non-executable file (mode 0o400).
        let execURL = DaemonBundle.bundleExecutableURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: execURL.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        try Data("#!/bin/sh\n".utf8).write(to: execURL)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o400], ofItemAtPath: execURL.path
        )

        let result = LaunchAgent.assessDaemonBundleInstallation(homeDirectory: home)
        #expect(result == .blocked(reason: .executableNotExecutable),
                "non-executable file must produce executableNotExecutable, got \(result)")
    }

    @Test("correct plist + executable binary → ok")
    func healthyInstallation() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }

        // Write the enabled plist.
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: plistURL.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        let enabled = LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: home)
        try enabled.write(to: plistURL, atomically: true, encoding: .utf8)

        // Create the executable (fake binary, mode 0o755).
        let execURL = DaemonBundle.bundleExecutableURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: execURL.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        try Data("#!/bin/sh\n".utf8).write(to: execURL)
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: execURL.path
        )

        let result = LaunchAgent.assessDaemonBundleInstallation(homeDirectory: home)
        guard case let .ok(gotPlistPath, gotExecPath) = result else {
            Issue.record("expected .ok for a healthy install, got \(result)")
            return
        }
        #expect(gotPlistPath == plistURL.path)
        #expect(gotExecPath == execURL.path)
    }

}
