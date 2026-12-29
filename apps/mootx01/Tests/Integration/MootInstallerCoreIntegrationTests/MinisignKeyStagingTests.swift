// MinisignKeyStagingTests.swift
//
// The minisign verifier stages its public key beside the signature and removes
// it on every path. Each run starts a real /bin/sh stub. The stalled stub's
// forced delay reproduces a startup race; a gate holds the 500 ms bound until it
// records or exits. This integration test is skipped by the unit run.
//
// One behaviour's tests (minisign key staging, with its fixtures), kept together under the small-files test rule.

import Foundation
import Testing
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif
@testable import MootInstallerCore

// MARK: - minisign bound fixtures (K-332)

/// The stalled stub's bound starts after its recording gate returns.
private let verifyTestTimeout: Duration = .milliseconds(500)

/// A scratch directory with the two file arguments the verifier passes through
/// as `-m` and `-x`. Each test removes the directory in a defer.
private func makeVerifyScratch() throws -> (dir: URL, checksums: URL, signature: URL) {
    let dir = FileManager.default.temporaryDirectory
        .appendingPathComponent("mootx01-minisign-bound-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    let checksums = dir.appendingPathComponent("checksums.txt")
    let signature = dir.appendingPathComponent("checksums.txt.minisig")
    try Data("stub checksums\n".utf8).write(to: checksums)
    try Data("stub signature\n".utf8).write(to: signature)
    return (dir, checksums, signature)
}

// MARK: - Staged minisign key fixtures (K-332 tempfile)

/// The embedded minisign public key, pinned byte for byte. The production
/// constant is file-private, so the staging tests compare against this copy:
/// a drift in the staged bytes, or in this pin, fails the staging tests.
private let embeddedMinisignPublicKey = """
untrusted comment: minisign public key BC4D1E6ABCB5B788
RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
"""

/// What a recording stub wrote during one `-V` run.
private struct StagedKeySighting {
    /// The `-p` argument the stub received.
    let keyPath: String
    /// The staged key's permission bits in octal, e.g. `600`, read from the
    /// stub's `cp -p` copy, which keeps the staged file's mode.
    let mode: String
    /// The staged key's text, copied while the stub ran.
    let content: String
}

/// Reads back what a recording stub wrote, or nil when it wrote nothing.
private func readStagedKeySighting(recordDir: URL) throws -> StagedKeySighting? {
    let keyPathFile = recordDir.appendingPathComponent("p.txt")
    let keyCopy = recordDir.appendingPathComponent("key.txt")
    guard FileManager.default.fileExists(atPath: keyPathFile.path),
          FileManager.default.fileExists(atPath: keyCopy.path)
    else { return nil }
    let keyPath = try String(contentsOf: keyPathFile, encoding: .utf8)
    let bits = try #require(try stagedPermissionBits(at: keyCopy), "the key copy must report its mode")
    let content = try String(contentsOf: keyCopy, encoding: .utf8)
    return StagedKeySighting(keyPath: keyPath, mode: String(bits, radix: 8), content: content)
}

/// Writes a `-V` stub that optionally delays, records the key and its mode with
/// `cp -p`, creates a ready marker, then runs `exitLine`. The record directory
/// sits outside the signature directory, so a sweep of the signature directory
/// sees only what the verifier left there.
/// The stalled path's delay forces the startup race; its gate waits for the marker
/// or process exit before the 500 ms bound starts.
private func writeKeyRecordingStub(
    at script: URL, recordDir: URL, preRecordLine: String, exitLine: String
) throws {
    let body = """
    #!/bin/sh
    \(preRecordLine)
    printf '%s' "$3" > "\(recordDir.path)/p.txt"
    cp -p "$3" "\(recordDir.path)/key.txt"
    : > "\(recordDir.path)/ready"
    \(exitLine)

    """
    try Data(body.utf8).write(to: script)
    try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: script.path)
}

/// One bounded `-V` run through a recording stub that exits with `exitLine`.
/// Returns what the stub recorded and the error the run threw, if any.
private func runVerifierThroughRecordingStub(
    named label: String,
    preRecordLine: String = "",
    exitLine: String,
    timeout: Duration,
    scratch: (dir: URL, checksums: URL, signature: URL),
    stubsDir: URL,
    beforeBound: (Process, URL) -> Void = { _, _ in }
) throws -> (sighting: StagedKeySighting?, thrown: Error?) {
    let recordDir = stubsDir.appendingPathComponent("record-\(label)", isDirectory: true)
    try FileManager.default.createDirectory(at: recordDir, withIntermediateDirectories: true)
    let script = stubsDir.appendingPathComponent("stub-\(label)")
    try writeKeyRecordingStub(
        at: script, recordDir: recordDir, preRecordLine: preRecordLine, exitLine: exitLine)

    var thrown: Error?
    do {
        try ReleaseDownloader.verifyMinisignSignature(
            checksumsURL: scratch.checksums,
            signatureURL: scratch.signature,
            executableURL: script,
            leadingArguments: [],
            timeout: timeout,
            beforeBound: { process in beforeBound(process, recordDir) })
    } catch {
        thrown = error
    }
    let sighting = try readStagedKeySighting(recordDir: recordDir)
    return (sighting, thrown)
}

/// The staged-key assertions every verifier path shares: the key the stub saw
/// was staged beside the signature, at mode 0600, holding the embedded bytes.
private func expectKeyStagedBesideSignature(
    _ sighting: StagedKeySighting?, sigDir: URL, path: String
) throws {
    let seen = try #require(sighting, "\(path): the verifier's stub recorded nothing")
    let stagedDir = URL(fileURLWithPath: seen.keyPath).deletingLastPathComponent()
    #expect(stagedCanonicalPath(stagedDir) == stagedCanonicalPath(sigDir),
        "\(path): the key must be staged beside the signature, not in \(stagedDir.path)")
    #expect(seen.mode == "600",
        "\(path): the staged key must be mode 0600, saw \(seen.mode)")
    #expect(seen.content == embeddedMinisignPublicKey,
        "\(path): the staged key must hold exactly the embedded public key")
}

/// Staging leftovers in `dir`: a staged key or a stderr capture the verifier
/// did not remove. Names only; the sweep does not follow links.
private func stagingLeftovers(in dir: URL) throws -> [String] {
    try FileManager.default.contentsOfDirectory(atPath: dir.path).filter {
        $0.hasPrefix("mootx01-minisign-pub-") || $0.hasPrefix("mootx01-minisign-stderr-")
    }
}

/// Asserts that nothing staged or captured remains in the signature directory.
private func expectNoStagingLeftovers(in dir: URL, path: String) throws {
    let leftovers = try stagingLeftovers(in: dir)
    #expect(leftovers.isEmpty,
        "\(path): nothing staged or captured may remain beside the signature: \(leftovers)")
}

/// The path with symlinks resolved, so `/var/...` and `/private/var/...` compare equal.
private func stagedCanonicalPath(_ url: URL) -> String {
    url.resolvingSymlinksInPath().standardizedFileURL.path
}

/// The POSIX permission bits of the item at `url`, or nil when none are reported.
private func stagedPermissionBits(at url: URL) throws -> Int? {
    let attributes = try FileManager.default.attributesOfItem(atPath: url.path)
    return (attributes[.posixPermissions] as? NSNumber)?.intValue
}

/// True when `error` is the verifier's fail-closed `signatureVerificationFailed`.
private func isSignatureVerificationFailure(_ error: Error?) -> Bool {
    guard let upgrade = error as? UpgradeError else { return false }
    if case .signatureVerificationFailed = upgrade { return true }
    return false
}

// MARK: - Tests

@Suite("ReleaseDownloader minisign key staging")
struct MinisignKeyStagingTests {

    /// Three verifier runs against one signature directory: one accepts, one
    /// rejects, and one stalls past its bound. The stalled stub delays before
    /// recording, and its gate holds the bound until it records. In each run the
    /// key is staged beside the signature at mode 0600 with the embedded bytes.
    /// Once the verifier returns, no staged key or stderr capture remains there.
    /// Each stub records from outside the signature directory.
    @Test func minisignKeyIsStagedBesideTheSignatureAndRemovedOnEveryPath() throws {
        let scratch = try makeVerifyScratch()
        defer { try? FileManager.default.removeItem(at: scratch.dir) }
        let stubsDir = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-minisign-stubs-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: stubsDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: stubsDir) }

        // Path 1: the verifier accepts. No throw, and the key is staged and removed.
        let accepted = try runVerifierThroughRecordingStub(
            named: "accepted", exitLine: "exit 0", timeout: ReleaseDownloader.minisignTimeout,
            scratch: scratch, stubsDir: stubsDir)
        #expect(accepted.thrown == nil, "an accepting run must not throw")
        try expectKeyStagedBesideSignature(accepted.sighting, sigDir: scratch.dir, path: "accepted")
        try expectNoStagingLeftovers(in: scratch.dir, path: "accepted")

        // Path 2: the verifier rejects. A non-zero exit must throw, and the key is still removed.
        let rejected = try runVerifierThroughRecordingStub(
            named: "rejected", exitLine: "exit 1", timeout: ReleaseDownloader.minisignTimeout,
            scratch: scratch, stubsDir: stubsDir)
        #expect(isSignatureVerificationFailure(rejected.thrown),
            "a rejecting run must throw signatureVerificationFailed")
        try expectKeyStagedBesideSignature(rejected.sighting, sigDir: scratch.dir, path: "rejected")
        try expectNoStagingLeftovers(in: scratch.dir, path: "rejected")

        // Path 3: the verifier stalls past its bound. The run is killed, the
        // verifier throws, and the key is still removed.
        let stalled = try runVerifierThroughRecordingStub(
            named: "stalled", preRecordLine: "sleep 1", exitLine: "exec /bin/sleep 60",
            timeout: verifyTestTimeout, scratch: scratch, stubsDir: stubsDir
        ) { process, recordDir in
            let ready = recordDir.appendingPathComponent("ready")
            while process.isRunning && !FileManager.default.fileExists(atPath: ready.path) {
                Thread.sleep(forTimeInterval: 0.01)
            }
        }
        #expect(isSignatureVerificationFailure(stalled.thrown),
            "a stalled run must throw signatureVerificationFailed at the bound")
        try expectKeyStagedBesideSignature(stalled.sighting, sigDir: scratch.dir, path: "stalled")
        try expectNoStagingLeftovers(in: scratch.dir, path: "stalled")
    }
}
