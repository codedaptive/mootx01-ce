// InstallDaemonBundleEnabledTests.swift
//
// Tests for LAUNCHD + RESIDENT-SERVICE LIFECYCLE — installer side
// (the CORE-09 suites; their shared temp-home helper is in Core09InstallerTestsSupport.swift).
//
// Coverage: installDaemonBundleEnabled — writes enabled plist, verifies by
// readback, confirms service identity + executable path, returns .installed.
// The LaunchAgent.activateDaemonBundleEnabled tests of this suite are in
// InstallDaemonBundleEnabledTests+Activation.swift.
//
// All tests are pure filesystem tests (no launchctl). Each test uses a
// UUID-named temp home so swift-testing parallel execution is safe.

import Foundation
import Testing
@testable import MootInstallerCore

// MARK: - installDaemonBundleEnabled

@Suite("CORE-09: installDaemonBundleEnabled — service identity + readback")
struct InstallDaemonBundleEnabledTests {

    @Test("writes plist, verifies by readback, and returns .installed")
    func happyPath() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }

        let status = LaunchAgent.installDaemonBundleEnabled(homeDirectory: home)

        // Must report .installed (not .installedDisabled).
        guard case let .installed(plistPath, dashboardURL) = status else {
            Issue.record("expected .installed, got \(status)")
            return
        }
        #expect(plistPath == DaemonBundle.launchAgentPlistURL(homeDirectory: home).path)
        // Dashboard URL is the resident daemon's loopback endpoint, not
        // the moot-mgr port — the daemon is a resident MCP server.
        #expect(dashboardURL.contains("4242") || dashboardURL.hasPrefix("http://127.0.0.1"),
                "dashboardURL should be the resident endpoint")

        // On-disk bytes must equal the enabled generator's canonical output
        // (installation reports success only when readback confirms).
        let onDisk = try String(contentsOfFile: plistPath, encoding: .utf8)
        #expect(onDisk == LaunchAgent.makeDaemonBundlePlistEnabled(homeDirectory: home))
    }

    @Test("service identity readback: label and executable path verify")
    func serviceIdentityVerifies() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }

        let status = LaunchAgent.installDaemonBundleEnabled(homeDirectory: home)
        guard case let .installed(plistPath, _) = status else {
            Issue.record("expected .installed, got \(status)")
            return
        }
        // Parse the on-disk plist and confirm the service identity fields.
        let data = try Data(contentsOf: URL(fileURLWithPath: plistPath))
        let obj = try PropertyListSerialization.propertyList(from: data, format: nil)
        let dict = try #require(obj as? [String: Any])
        // Service identity: the label must be the bundle's launchAgentLabel.
        #expect(dict["Label"] as? String == DaemonBundle.launchAgentLabel,
                "service identity label must match DaemonBundle.launchAgentLabel")
        // Executable path: ProgramArguments[0] must be the bundle's executable.
        let args = try #require(dict["ProgramArguments"] as? [String])
        #expect(args.first == DaemonBundle.bundleExecutableURL(homeDirectory: home).path,
                "executable path must be inside the bundle's Contents/MacOS")
    }

    @Test("a corrupted post-write readback is reported as launchctlFailed")
    func readbackMismatchReported() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }
        // Pre-create the plist location as a DIRECTORY so the write fails
        // and the readback cannot match.
        let plistURL = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: plistURL, withIntermediateDirectories: true
        )
        let status = LaunchAgent.installDaemonBundleEnabled(homeDirectory: home)
        guard case .launchctlFailed = status else {
            Issue.record("expected .launchctlFailed for a directory-at-plist-path, got \(status)")
            return
        }
    }

    @Test("installDaemonBundleEnabled is idempotent: a second call succeeds")
    func idempotent() throws {
        let home = try makeTempHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let first = LaunchAgent.installDaemonBundleEnabled(homeDirectory: home)
        let second = LaunchAgent.installDaemonBundleEnabled(homeDirectory: home)
        guard case .installed = first, case .installed = second else {
            Issue.record("expected both calls to return .installed, got \(first) / \(second)")
            return
        }
    }
}
