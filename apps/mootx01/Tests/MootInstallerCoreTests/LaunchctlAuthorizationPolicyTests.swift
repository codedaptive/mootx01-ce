// LaunchctlAuthorizationPolicyTests.swift
//
// V1–V7: the pure policy `launchctlAuthorized(targetHome:processHome:realHome:)`.
// Part of the launchctl-isolation tests: the policy, coverage and file invariant
// are described in LaunchctlIsolationTestsSupport.swift.

#if os(macOS)

import Foundation
import Testing
@testable import MootInstallerCore

/// Evaluates the pure authorization policy under a recorder. The policy spawns
/// nothing, but the file-wide invariant is that every LaunchAgent call goes
/// through the executor seam, so the policy is evaluated there too.
private func authorizedUnderRecorder(
    target: URL,
    processHome: String?,
    realHome: String
) -> Bool {
    let recorder = LaunchctlIsolationRecorder()
    return LaunchAgent.$launchctlExecutor.withValue(recorder.executor) {
        LaunchAgent.launchctlAuthorized(
            targetHome: target, processHome: processHome, realHome: realHome
        )
    }
}

// MARK: - Authorization policy (pure vectors)

// The policy vectors pass `realHome` as the raw temp path. On macOS that path
// runs through the /var -> /private/var symlink, so a passing V1 also proves
// the policy canonicalises `realHome`, not only the operated-on home.

@Suite("LaunchAgent launchctl isolation: authorization policy")
struct LaunchctlAuthorizationPolicyTests {

    /// V1: the normal case. The operated-on home and the process HOME are both
    /// the real home, so this is the only shape that may reach launchd.
    @Test("V1: target = real home and HOME = real home is authorized")
    func v1RealTargetRealProcessHome() throws {
        let real = try isolationTempDir("real")
        defer { removeIsolationTree(real) }
        #expect(authorizedUnderRecorder(
            target: real, processHome: real.path, realHome: real.path) == true)
    }

    /// V2: an unset HOME counts as the real home (the contract's rule for nil),
    /// so an unset HOME alone does not refuse.
    @Test("V2: target = real home and HOME unset (nil) is authorized")
    func v2NilProcessHomeIsRealHome() throws {
        let real = try isolationTempDir("real")
        defer { removeIsolationTree(real) }
        #expect(authorizedUnderRecorder(
            target: real, processHome: nil, realHome: real.path) == true)
    }

    /// V2b: an empty HOME is treated exactly like an unset one. An empty value
    /// carries no home at all, so it must not read as a foreign home.
    @Test("V2b: target = real home and HOME empty string is authorized")
    func v2bEmptyProcessHomeIsRealHome() throws {
        let real = try isolationTempDir("real")
        defer { removeIsolationTree(real) }
        #expect(authorizedUnderRecorder(
            target: real, processHome: "", realHome: real.path) == true)
    }

    /// V3: a trailing slash is spelling, not a different home, so it must not
    /// change the answer.
    @Test("V3: target = real home with trailing slash and HOME = real home is authorized")
    func v3TrailingSlashIsIgnored() throws {
        let real = try isolationTempDir("real")
        defer { removeIsolationTree(real) }
        let withSlash = URL(fileURLWithPath: real.path + "/", isDirectory: true)
        #expect(authorizedUnderRecorder(
            target: withSlash, processHome: real.path, realHome: real.path) == true)
    }

    /// V4: a symlink that points at the real home is the real home. Authorization
    /// compares where a path really points. Without symlink resolution, a link
    /// at a real-looking path could make a scratch directory pass for the real one.
    @Test("V4: target = symlink resolving to real home and HOME = real home is authorized")
    func v4SymlinkToRealHomeIsAuthorized() throws {
        let real = try isolationTempDir("real")
        let linkHost = try isolationTempDir("link-host")
        defer {
            removeIsolationTree(real)
            removeIsolationTree(linkHost)
        }
        let link = linkHost.appendingPathComponent("home-alias", isDirectory: false)
        try FileManager.default.createSymbolicLink(at: link, withDestinationURL: real)
        #expect(authorizedUnderRecorder(
            target: link, processHome: real.path, realHome: real.path) == true)
    }

    /// V5: a scratch target with the real process HOME is refused. This is the
    /// core hazard: a helper pointed at a scratch home must never reach launchd.
    @Test("V5: target = scratch home and HOME = real home is refused")
    func v5ScratchTargetRealProcessHomeRefused() throws {
        let real = try isolationTempDir("real")
        let scratch = try isolationTempDir("scratch")
        defer {
            removeIsolationTree(real)
            removeIsolationTree(scratch)
        }
        #expect(authorizedUnderRecorder(
            target: scratch, processHome: real.path, realHome: real.path) == false)
    }

    /// V6: the real target with a scratch process HOME is refused. The process
    /// environment is a second, independent gate: a real home alone is not enough
    /// when the process itself is running under a substituted HOME.
    @Test("V6: target = real home and HOME = scratch home is refused")
    func v6RealTargetScratchProcessHomeRefused() throws {
        let real = try isolationTempDir("real")
        let scratch = try isolationTempDir("scratch")
        defer {
            removeIsolationTree(real)
            removeIsolationTree(scratch)
        }
        #expect(authorizedUnderRecorder(
            target: real, processHome: scratch.path, realHome: real.path) == false)
    }

    /// V7: a scratch target under a scratch process HOME is refused. Both gates
    /// fail together here, the case a substituted-HOME test harness produces.
    @Test("V7: target = scratch home and HOME = scratch home is refused")
    func v7ScratchTargetScratchProcessHomeRefused() throws {
        let real = try isolationTempDir("real")
        let scratch = try isolationTempDir("scratch")
        defer {
            removeIsolationTree(real)
            removeIsolationTree(scratch)
        }
        #expect(authorizedUnderRecorder(
            target: scratch, processHome: scratch.path, realHome: real.path) == false)
    }
}

#endif
