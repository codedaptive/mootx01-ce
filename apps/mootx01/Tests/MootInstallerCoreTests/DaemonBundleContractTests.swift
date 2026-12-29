// DaemonBundleContractTests.swift
//
// Daemon bundle installer parity (BRR §3.7-3.12).
//
// The signed app-like daemon bundle contract: one Swift constant surface
// (DaemonBundle) that the LaunchAgent plist, the pkg payload, the Makefile,
// build-pkg.sh, and release.yml all spell identically — verified here and in
// DistributionParityTests.swift (release.yml in DistributionReleaseParityTests) so
// generated and manual sources cannot diverge. Status accuracy
// (HonestStatusTests.swift): registration, PID, or an answering port is NEVER
// reported as a running/ready server.

import Foundation
import Testing
@testable import MootInstallerCore

@Suite("Daemon bundle constants and LaunchAgent contract (MACD-2c2)")
struct DaemonBundleContractTests {

    @Test("the constant surface spells the bundle artifact exactly once")
    func constantSurface() {
        let home = URL(fileURLWithPath: "/Users/test", isDirectory: true)
        #expect(DaemonBundle.bundleName == "Mootx01DaemonProvider.app")
        #expect(DaemonBundle.executableName == "Mootx01DaemonProvider")
        #expect(DaemonBundle.launchAgentLabel == "com.codedaptive.mootx01.daemon")
        #expect(DaemonBundle.residentModeArgument == "resident")
        #expect(
            DaemonBundle.installedBundleURL(homeDirectory: home).path ==
            "/Users/test/.mootx01/bin/Mootx01DaemonProvider.app"
        )
        #expect(
            DaemonBundle.bundleExecutableURL(homeDirectory: home).path ==
            "/Users/test/.mootx01/bin/Mootx01DaemonProvider.app/Contents/MacOS/Mootx01DaemonProvider"
        )
        #expect(
            DaemonBundle.launchAgentPlistURL(homeDirectory: home).path ==
            "/Users/test/Library/LaunchAgents/com.codedaptive.mootx01.daemon.plist"
        )
        // The daemon-bundle label never collides with the legacy raw-serve label — the
        // legacy artifact is retained until authenticated readiness.
        #expect(DaemonBundle.launchAgentLabel != MootPaths.daemonLabel)
    }

    @Test("ProgramArguments point INSIDE the bundle Contents/MacOS, never at a raw binary")
    func programArgumentsInsideBundle() {
        let home = URL(fileURLWithPath: "/Users/test", isDirectory: true)
        let arguments = DaemonBundle.programArguments(homeDirectory: home)
        #expect(arguments == [
            "/Users/test/.mootx01/bin/Mootx01DaemonProvider.app/Contents/MacOS/Mootx01DaemonProvider",
            "resident",
        ])
        #expect(arguments[0].contains("/Contents/MacOS/"))
        // The forbidden raw form: a bare CLI binary with "serve".
        #expect(!arguments.contains("serve"))
    }

    @Test("the bundle plist is the DISABLED-install variant: no RunAtLoad, no KeepAlive")
    func disabledInstallVariant() throws {
        let home = URL(fileURLWithPath: "/Users/test", isDirectory: true)
        let plist = LaunchAgent.makeDaemonBundlePlist(homeDirectory: home)
        let object = try PropertyListSerialization.propertyList(
            from: Data(plist.utf8), format: nil
        )
        let dict = try #require(object as? [String: Any])
        #expect(dict["Label"] as? String == DaemonBundle.launchAgentLabel)
        #expect(dict["RunAtLoad"] as? Bool == false)
        #expect(dict["KeepAlive"] as? Bool == false)
        let arguments = try #require(dict["ProgramArguments"] as? [String])
        #expect(arguments == DaemonBundle.programArguments(homeDirectory: home))
    }

    @Test("installDaemonBundleDisabled writes the plist, verifies it by readback, and never bootstraps")
    func disabledInstallWritesAndVerifies() throws {
        let fm = FileManager.default
        let home = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
            .appendingPathComponent("bundle-test-\(UUID().uuidString)", isDirectory: true)
        try fm.createDirectory(at: home, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: home) }
        let status = LaunchAgent.installDaemonBundleDisabled(homeDirectory: home)
        guard case .installedDisabled(let plistPath) = status else {
            Issue.record("expected installedDisabled, got \(status)")
            return
        }
        #expect(plistPath == DaemonBundle.launchAgentPlistURL(homeDirectory: home).path)
        // Readback validation: the on-disk bytes ARE the generator's.
        let onDisk = try String(contentsOfFile: plistPath, encoding: .utf8)
        #expect(onDisk == LaunchAgent.makeDaemonBundlePlist(homeDirectory: home))
    }

    @Test("a corrupted post-write readback is reported, not ignored")
    func readbackMismatchReported() throws {
        let fm = FileManager.default
        let home = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
            .appendingPathComponent("bundle-test-\(UUID().uuidString)", isDirectory: true)
        try fm.createDirectory(at: home, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: home) }
        // Pre-create the plist path as a DIRECTORY so the write fails.
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        try fm.createDirectory(at: plistURL, withIntermediateDirectories: true)
        let status = LaunchAgent.installDaemonBundleDisabled(homeDirectory: home)
        guard case .launchctlFailed = status else {
            Issue.record("expected a reported failure, got \(status)")
            return
        }
    }
}
