// ReleaseDownloaderTests+MinisignBound.swift
//
// One behaviour's tests (the minisign verification bound, K-332) and their fixtures, kept together under the small-files test rule.

import Foundation
import Testing
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
@testable import MootInstallerCore

// MARK: - minisign bound fixtures (K-332)

/// The stub runs verification directly, so a short bound exercises timeout
/// handling without a separate startup probe. Pin the diagnostic at that bound.
private let verifyTestTimeout: Duration = .milliseconds(500)
private let verifyTimeoutText500ms =
    "minisign -V verification timed out after 500 ms and was killed; release signature not verified"

/// The install hint for an absent minisign, pinned byte for byte (K-332 ruling 3).
private let expectedInstallHint =
    "minisign is required for release signature verification but was not found. "
    + "Install minisign: Debian/Ubuntu: apt-get install minisign | Arch: pacman -S minisign | "
    + "Fedora: dnf install minisign | Homebrew: brew install minisign | "
    + "Source: https://github.com/jedisct1/minisign"

/// Writes a shell stub that records its pid and `exec`s a 120 s sleeper. The
/// sleeper symlink preserves the unique scratch path in argv, so either stage
/// can be found even if the shell is killed before writing its pid.
private func writeStallingStub(in dir: URL) throws -> (script: URL, pidfile: URL) {
    let pidfile = dir.appendingPathComponent("stub.pid")
    let script = dir.appendingPathComponent("minisign-stall")
    let sleeper = dir.appendingPathComponent("stall-sleep")
    try FileManager.default.createSymbolicLink(at: sleeper, withDestinationURL: URL(fileURLWithPath: "/bin/sleep"))
    let body = "#!/bin/sh\necho $$ > \"\(pidfile.path)\"\nexec \"\(sleeper.path)\" 120\n"
    try Data(body.utf8).write(to: script)
    try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: script.path)
    return (script, pidfile)
}

/// Nil is valid if killed before opening the pidfile or between open and write.
/// Other read errors and malformed pids must not silently skip the reap check.
private func recordedPid(_ pidfile: URL) throws -> pid_t? {
    guard FileManager.default.fileExists(atPath: pidfile.path) else { return nil }
    let text = try String(contentsOf: pidfile, encoding: .utf8)
        .trimmingCharacters(in: .whitespacesAndNewlines)
    guard !text.isEmpty else { return nil }
    let pid = try #require(pid_t(text), "stub pid must be numeric")
    try #require(pid > 0, "stub pid must identify one process")
    return pid
}

/// True when no process has `pid`: `kill(pid, 0)` fails with ESRCH. A zombie
/// (killed but never reaped) still answers signal 0, so this also shows that
/// the verifier reaped its child.
private func processIsGone(_ pid: pid_t) -> Bool {
    kill(pid, 0) == -1 && errno == ESRCH
}

/// Check the recorded pid for reaping when available, and always check both
/// stub stages by their unique path so a pre-pidfile timeout is covered too.
private func assertNoStubRemains(in dir: URL, pidfile: URL) throws {
    if let pid = try recordedPid(pidfile) {
        #expect(processIsGone(pid),
            "the killed child (pid \(pid)) must be gone and reaped: kill(pid, 0) == -1 with ESRCH")
    }

    // A file avoids filling a pipe with a large process table during the wait.
    let snapshot = dir.appendingPathComponent("processes.txt")
    try Data().write(to: snapshot)
    let output = try FileHandle(forWritingTo: snapshot)
    defer { try? output.close() }
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/bin/ps")
    process.arguments = ["-A", "-ww", "-o", "pid=", "-o", "args="]
    process.standardInput = FileHandle.nullDevice
    process.standardOutput = output
    process.standardError = FileHandle.nullDevice
    try ReleaseDownloader.runBoundedMinisignProcess(process, timeout: .seconds(30))
    try #require(process.terminationStatus == 0, "process listing must succeed")
    // Lossy decode: the system-wide listing can carry non-UTF-8 argv from
    // unrelated processes, and the marker match only needs the scratch path.
    let processes = try String(decoding: Data(contentsOf: snapshot), as: UTF8.self)
    let leftovers = processes.split(separator: "\n").filter { $0.contains(dir.path) }
    #expect(leftovers.isEmpty, "stub processes remain: \(leftovers)")
}

extension ReleaseDownloaderTests {
    // MARK: minisign verification bound (K-332)

    /// A minisign -V run that never exits must be killed at the injected bound,
    /// must fail closed with the verify timeout text, and must be reaped. The
    /// stub stalls for 120 s, so an unbounded verifier fails the exact timeout-text
    /// and elapsed < 30 s assertions. The path check also covers a kill before
    /// the stub records its pid.
    @Test func minisignVerifyThatNeverExitsIsKilledAtTheBound() throws {
        let scratch = try makeVerifyScratch()
        defer { try? FileManager.default.removeItem(at: scratch.dir) }
        let (stub, pidfile) = try writeStallingStub(in: scratch.dir)

        let started = ContinuousClock.now
        var thrown: Error?
        do {
            try ReleaseDownloader.verifyMinisignSignature(
                checksumsURL: scratch.checksums,
                signatureURL: scratch.signature,
                executableURL: stub,
                leadingArguments: [],
                timeout: verifyTestTimeout)
        } catch {
            thrown = error
        }
        let elapsed = ContinuousClock.now - started
        try assertNoStubRemains(in: scratch.dir, pidfile: pidfile)

        if let upgrade = thrown as? UpgradeError,
           case .signatureVerificationFailed(let payload) = upgrade {
            #expect(payload == verifyTimeoutText500ms,
                "a run that outlives a 500 ms bound must fail with the verify timeout text")
        } else {
            Issue.record("Expected UpgradeError.signatureVerificationFailed(timeout text), got \(String(describing: thrown))")
        }
        #expect(elapsed >= verifyTestTimeout,
            "the run must not be abandoned before the bound (elapsed \(elapsed))")
        #expect(elapsed < .seconds(30),
            "the run must be killed at the bound, not wait out the stub's 120 s stall (elapsed \(elapsed))")
    }

    /// An absent minisign must surface the install hint, not the raw `env`
    /// diagnostic. `/usr/bin/env` exits 127 when it cannot find the named program;
    /// the verifier must map that exit to the shared install hint.
    @Test func absentMinisignGivesTheInstallHint() throws {
        let scratch = try makeVerifyScratch()
        defer { try? FileManager.default.removeItem(at: scratch.dir) }

        do {
            try ReleaseDownloader.verifyMinisignSignature(
                checksumsURL: scratch.checksums,
                signatureURL: scratch.signature,
                executableURL: URL(fileURLWithPath: "/usr/bin/env"),
                leadingArguments: ["mootx01-no-such-minisign-\(UUID().uuidString)"],
                timeout: ReleaseDownloader.minisignTimeout)
            Issue.record("Expected UpgradeError.signatureVerificationFailed — an absent minisign must not verify")
        } catch let e as UpgradeError {
            if case .signatureVerificationFailed(let payload) = e {
                #expect(payload == expectedInstallHint,
                    "an absent minisign must give the install hint, byte for byte")
            } else {
                Issue.record("Wrong UpgradeError case: expected signatureVerificationFailed, got \(e)")
            }
        } catch {
            Issue.record("Unexpected error type (expected UpgradeError.signatureVerificationFailed): \(error)")
        }
    }
}
