// LaunchctlScratchHomeBehaviourTests+FailClosed.swift
//
// B6–B10: the launchd daemon control and status checks fail closed on a
// scratch home, and the permission check reads the HOME it is handed.
// Part of the launchctl-isolation tests: the policy, coverage and file invariant
// are described in LaunchctlIsolationTestsSupport.swift.

#if os(macOS)

import Foundation
import Testing
@testable import MootInstallerCore

extension LaunchctlScratchHomeBehaviourTests {

    /// B6: the migrator's launchd daemon control fails closed on a scratch home.
    /// It reports "running" and "stop failed", the conservative answers, so a
    /// caller that checks either one cannot conclude the daemon is down.
    @Test("B6: DaemonControl.launchd fails closed on a scratch home")
    func b6DaemonControlFailsClosed() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        let recorder = LaunchctlIsolationRecorder()

        let observed = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) { () -> (running: Bool, stopped: Bool) in
            let daemon = EstateEncryptionMigrator.DaemonControl.launchd(homeDirectory: home)
            return (running: daemon.isRunning(), stopped: daemon.stop())
        }

        #expect(observed.running == true)
        #expect(observed.stopped == false)
        #expect(recorder.calls.isEmpty)
    }

    /// B8: the seam carries authorized calls. On a permitted machine the status
    /// check must reach the executor with exactly one `print` for the daemon
    /// target. On any other machine it must reach nothing and report "not
    /// running". Either way no real launchctl runs from this file.
    @Test("B8: isDaemonRunning reaches the executor only when the home is permitted")
    func b8AuthorizedStatusCheckReachesExecutor() throws {
        let recorder = LaunchctlIsolationRecorder()

        let observed = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            (
                permitted: LaunchAgent.launchctlPermitted(
                    homeDirectory: FileManager.default.homeDirectoryForCurrentUser
                ),
                running: LaunchAgent.isDaemonRunning()
            )
        }

        // The recorder answers `print` with exit 1, so the status check is false
        // on either branch: a loaded job would answer 0.
        #expect(observed.running == false)
        if observed.permitted {
            #expect(recorder.calls == [["print", "gui/\(getuid())/\(MootPaths.daemonLabel)"]])
        } else {
            #expect(recorder.calls.isEmpty)
        }
    }

    /// B9: the shipping activation boundary refuses on a scratch home. This is
    /// the path `mootx01 install` and `upgrade` take. It writes and verifies the
    /// enabled plist first, then the bootstrap is refused with zero launchctl
    /// calls. This case is beyond the listed vectors. The public overload takes
    /// no injection point, so the injectable form in B1 through B5 does not cover
    /// this production path.
    @Test("B9: activateDaemonBundleEnabled on a scratch home is refused with zero calls")
    func b9ActivationRefused() throws {
        let home = try isolationTempDir("home")
        defer { removeIsolationTree(home) }
        let executable = DaemonBundle.bundleExecutableURL(homeDirectory: home)
        try FileManager.default.createDirectory(
            at: executable.deletingLastPathComponent(), withIntermediateDirectories: true
        )
        #expect(FileManager.default.createFile(atPath: executable.path, contents: Data()))
        try FileManager.default.setAttributes(
            [.posixPermissions: 0o755], ofItemAtPath: executable.path
        )
        let recorder = LaunchctlIsolationRecorder()

        let status = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            LaunchAgent.activateDaemonBundleEnabled(homeDirectory: home)
        }

        guard case let .launchctlFailed(detail) = status else {
            Issue.record("expected .launchctlFailed, got \(status)")
            return
        }
        #expect(detail.contains(LaunchAgent.launchctlRefusalMarker))
        #expect(recorder.calls.isEmpty)
        #expect(FileManager.default.fileExists(
            atPath: DaemonBundle.launchAgentPlistURL(homeDirectory: home).path))
    }

    /// B10: the process-HOME leg of the permission check reads the HOME it is
    /// handed, not the live process HOME. The target is the password-database home,
    /// so the target leg passes on its own, and a scratch HOME must still be refused.
    /// The two control cases pass the real home as HOME, and an empty environment,
    /// which carries no home at all. Both are permitted. The environment is passed
    /// explicitly, so the test never changes the HOME of the test process.
    @Test("B10: launchctlPermitted reads the HOME it is handed, not the live process HOME")
    func b10ProcessHomeLegIsRead() throws {
        guard let entry = getpwuid(getuid()), let dir = entry.pointee.pw_dir else {
            Issue.record("the uid has no password entry, so the real home cannot be established")
            return
        }
        let realHome = String(cString: dir)
        let realHomeURL = URL(fileURLWithPath: realHome, isDirectory: true)
        let scratch = try isolationTempDir("home")
        defer { removeIsolationTree(scratch) }
        let recorder = LaunchctlIsolationRecorder()

        let permitted = LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
            (
                scratchHome: LaunchAgent.launchctlPermitted(
                    homeDirectory: realHomeURL, environment: ["HOME": scratch.path]
                ),
                realHomeEnv: LaunchAgent.launchctlPermitted(
                    homeDirectory: realHomeURL, environment: ["HOME": realHome]
                ),
                emptyEnv: LaunchAgent.launchctlPermitted(
                    homeDirectory: realHomeURL, environment: [:]
                )
            )
        }

        #expect(permitted.scratchHome == false)
        #expect(permitted.realHomeEnv == true)
        #expect(permitted.emptyEnv == true)
        #expect(recorder.calls.isEmpty)
    }
}

#endif
