// LaunchctlScratchHomeBehaviourTests+Refusals.swift
//
// B0–B4: every install, restart and start entry point refuses a scratch home
// without reaching the executor.
// Part of the launchctl-isolation tests: the policy, coverage and file invariant
// are described in LaunchctlIsolationTestsSupport.swift.

#if os(macOS)

import Foundation
import Testing
@testable import MootInstallerCore

/// An executable file inside `home` that `install` accepts as the moot-mgr
/// binary. It is never run: the refusal happens before any process could start.
private func makeFakeManBinary(in home: URL) throws -> String {
    let url = home.appendingPathComponent("fake-moot-mgr", isDirectory: false)
    try Data("#!/bin/sh\nexit 0\n".utf8).write(to: url)
    try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: url.path)
    return url.path
}

extension LaunchctlScratchHomeBehaviourTests {

    /// B0: the permission check reports a scratch home as not permitted. This is
    /// the answer the fail-closed behaviour in B1 through B9 relies on.
    @Test("B0: launchctlPermitted is false for a scratch home")
    func b0PermittedFalseForScratchHome() throws {
        let scratch = try isolationTempDir("home")
        defer { removeIsolationTree(scratch) }
        let recorder = LaunchctlIsolationRecorder()
        let permitted = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.launchctlPermitted(homeDirectory: scratch)
        }
        #expect(permitted == false)
    }

    /// B1: `install` on a scratch home is refused before any launchctl call, and
    /// the refusal names the marker. The plist is still written into the scratch
    /// home, because a file write is not a launchd operation. That keeps the
    /// scratch run observable without touching the live job.
    @Test("B1: install on a scratch home is refused with zero launchctl calls")
    func b1InstallRefused() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        let binary = try makeFakeManBinary(in: home)
        let recorder = LaunchctlIsolationRecorder()

        let status = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.install(mgrBinaryPath: binary, homeDirectory: home)
        }

        guard case let .launchctlFailed(detail) = status else {
            Issue.record("expected .launchctlFailed, got \(status)")
            return
        }
        #expect(detail.contains(LaunchAgent.launchctlRefusalMarker))
        #expect(recorder.calls.isEmpty)
        #expect(FileManager.default.fileExists(
            atPath: MootPaths.launchAgentPlistURL(homeDirectory: home).path))
    }

    /// B2: `installDaemon` on a scratch home is refused the same way. The daemon
    /// is the resident service users actually depend on, so it gets its own check.
    @Test("B2: installDaemon on a scratch home is refused with zero launchctl calls")
    func b2InstallDaemonRefused() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        let binary = try makeFakeManBinary(in: home)
        let recorder = LaunchctlIsolationRecorder()

        let status = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.installDaemon(
                binaryPath: binary,
                homeDirectory: home,
                environment: ["MOOTX01_HTTP_PORT": "4242"]
            )
        }

        guard case let .launchctlFailed(detail) = status else {
            Issue.record("expected .launchctlFailed, got \(status)")
            return
        }
        #expect(detail.contains(LaunchAgent.launchctlRefusalMarker))
        #expect(recorder.calls.isEmpty)
        #expect(FileManager.default.fileExists(
            atPath: MootPaths.daemonPlistURL(homeDirectory: home).path))
    }

    /// B3: `restart` with both plists present is refused. Without the refusal,
    /// `restart` would bootout and bootstrap the operator's live daemon and
    /// moot-mgr, which is the exact outage this seam exists to prevent.
    @Test("B3: restart on a scratch home is refused with zero launchctl calls")
    func b3RestartRefused() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        try writePlaceholderPlist(at: MootPaths.daemonPlistURL(homeDirectory: home))
        try writePlaceholderPlist(at: MootPaths.launchAgentPlistURL(homeDirectory: home))
        let recorder = LaunchctlIsolationRecorder()

        let status = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.restart(homeDirectory: home)
        }

        guard case let .launchctlFailed(detail) = status else {
            Issue.record("expected .launchctlFailed, got \(status)")
            return
        }
        #expect(detail.contains(LaunchAgent.launchctlRefusalMarker))
        #expect(recorder.calls.isEmpty)
    }

    /// B4: `startDaemon` with a daemon plist present reports failure and makes
    /// no call. A plist-present start means a bootstrap, and a bootstrap of a
    /// scratch plist would replace the live registration.
    @Test("B4: startDaemon on a scratch home is refused with zero launchctl calls")
    func b4StartDaemonRefused() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        try writePlaceholderPlist(at: MootPaths.daemonPlistURL(homeDirectory: home))
        let recorder = LaunchctlIsolationRecorder()

        let started = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.startDaemon(homeDirectory: home)
        }

        #expect(started == false)
        #expect(recorder.calls.isEmpty)
    }
}

#endif
