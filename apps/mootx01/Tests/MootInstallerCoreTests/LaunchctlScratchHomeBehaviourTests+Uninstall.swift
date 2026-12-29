// LaunchctlScratchHomeBehaviourTests+Uninstall.swift
//
// B5–B5c: uninstall on a scratch home sends no bootout and removes its plist.
// Part of the launchctl-isolation tests: the policy, coverage and file invariant
// are described in LaunchctlIsolationTestsSupport.swift.

#if os(macOS)

import Foundation
import Testing
@testable import MootInstallerCore

extension LaunchctlScratchHomeBehaviourTests {

    /// B5: `uninstall` on a scratch home sends no bootout. Removing the scratch
    /// plist file is still correct, because a file that was never loaded cannot
    /// affect a running job. The bootout is the call that must not reach launchd.
    @Test("B5: uninstall on a scratch home sends no bootout and removes its plist")
    func b5UninstallRefusedAndPlistRemoved() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        let plist = MootPaths.launchAgentPlistURL(homeDirectory: home)
        try writePlaceholderPlist(at: plist)
        let recorder = LaunchctlIsolationRecorder()

        LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.uninstall(homeDirectory: home)
        }

        #expect(recorder.calls.isEmpty)
        #expect(!FileManager.default.fileExists(atPath: plist.path))
    }

    /// B5b: `uninstallDaemon` on a scratch home behaves like B5 for the resident
    /// daemon's label. The daemon is the job most at risk from a stray bootout.
    @Test("B5b: uninstallDaemon on a scratch home sends no bootout and removes its plist")
    func b5bUninstallDaemonRefusedAndPlistRemoved() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        let plist = MootPaths.daemonPlistURL(homeDirectory: home)
        try writePlaceholderPlist(at: plist)
        let recorder = LaunchctlIsolationRecorder()

        LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.uninstallDaemon(homeDirectory: home)
        }

        #expect(recorder.calls.isEmpty)
        #expect(!FileManager.default.fileExists(atPath: plist.path))
    }

    /// B5c: `uninstallDaemonBundle` on a scratch home behaves like B5 for the
    /// bundle-form daemon label, which is a separate registration from the
    /// legacy raw-serve plist and so needs its own check.
    @Test("B5c: uninstallDaemonBundle on a scratch home sends no bootout and removes its plist")
    func b5cUninstallDaemonBundleRefusedAndPlistRemoved() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        let plist = DaemonBundle.launchAgentPlistURL(homeDirectory: home)
        try writePlaceholderPlist(at: plist)
        let recorder = LaunchctlIsolationRecorder()

        LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.uninstallDaemonBundle(homeDirectory: home)
        }

        #expect(recorder.calls.isEmpty)
        #expect(!FileManager.default.fileExists(atPath: plist.path))
    }
}

#endif
