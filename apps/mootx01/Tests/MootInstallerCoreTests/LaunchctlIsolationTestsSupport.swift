// LaunchctlIsolationTestsSupport.swift
//
// Shared helpers for the launchctl-isolation tests
// (LaunchctlAuthorizationPolicyTests, LaunchctlScratchHomeBehaviourTests).
//
// Live-job protection for the launchd seam.
//
// `LaunchAgent` issues /bin/launchctl against `gui/<uid>/<real label>`, and
// launchd keys jobs by that label, not by the HOME a caller passes in. A
// scratch home therefore isolates nothing: a test that boots out a scratch
// plist boots out the operator's LIVE daemon. The fix is one choke point,
// `runLaunchctl(_:homeDirectory:)`, that refuses unless the home being operated
// on AND the process HOME both resolve to the real user home, plus an
// injectable executor so tests can observe calls without spawning them.
//
// Coverage:
//   • V1–V7: the pure policy `launchctlAuthorized(targetHome:processHome:realHome:)`.
//   • B0–B10: behaviour on a scratch home. Every entry point refuses without
//     reaching the executor, and the launchd daemon control fails closed by
//     reporting "running" and "stop failed", the conservative answers. B10 is the
//     process-HOME leg of the permission check, driven through an injected
//     environment so the production function is the one under test.
//
// Invariant for these test files: every call into LaunchAgent runs inside
// `LaunchAgent.$launchctlExecutor.withValue(recorder.executor) { ... }`
// (LaunchctlIsolationRecorder.swift), so no test in them can reach the real
// /bin/launchctl.

#if os(macOS)

import Foundation
import Testing
@testable import MootInstallerCore

// MARK: - Helpers

/// A fresh, empty directory under the system temp dir. Each test owns one, so
/// parallel swift-testing execution cannot share state.
func isolationTempDir(_ tag: String) throws -> URL {
    let url = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
        .appendingPathComponent("launchctl-isolation-\(tag)-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
    return url
}

/// Removes a test-owned directory tree. Failures are ignored: a leftover temp
/// directory cannot affect launchd, and it must not mask the real assertion.
func removeIsolationTree(_ url: URL) {
    try? FileManager.default.removeItem(at: url)
}

/// Writes a placeholder plist at `url`, creating its parent directory. The
/// bytes are never parsed: these tests only need the file to exist on disk.
func writePlaceholderPlist(at url: URL) throws {
    try FileManager.default.createDirectory(
        at: url.deletingLastPathComponent(), withIntermediateDirectories: true
    )
    try Data("placeholder".utf8).write(to: url)
}

#endif
