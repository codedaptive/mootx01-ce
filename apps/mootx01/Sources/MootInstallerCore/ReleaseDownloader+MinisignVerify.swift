// ReleaseDownloader+MinisignVerify.swift
//
// Verifies the detached minisign signature over checksums.txt with the
// embedded public key.

import Foundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

private let minisignPublicKey = """
untrusted comment: minisign public key BC4D1E6ABCB5B788
RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12
"""

extension ReleaseDownloader {
    /// Verify the detached minisign signature over checksums.txt with the embedded
    /// public key, bounded by `minisignTimeout`. Fails closed on a placeholder key,
    /// timeout, or invalid signature; a launch failure or `/usr/bin/env` exit 127
    /// reports `minisignInstallHint`.
    ///
    /// Visibility is `internal` (not `private`) because it is the default value
    /// of the test initializer's injectable `verifySignature` parameter — Swift
    /// requires a default-argument expression to be visible at the call site,
    /// and `ReleaseDownloaderTests` constructs downloaders via `@testable import`.
    internal static func verifyMinisignSignature(checksumsURL: URL, signatureURL: URL) throws {
        try verifyMinisignSignature(
            checksumsURL: checksumsURL,
            signatureURL: signatureURL,
            executableURL: URL(fileURLWithPath: "/usr/bin/env"),
            leadingArguments: ["minisign"],
            timeout: minisignTimeout)
    }

    /// The seam under `verifyMinisignSignature(checksumsURL:signatureURL:)`: runs
    /// `executableURL` with `leadingArguments` followed by `-V -p <key> -m
    /// <checksumsURL> -x <signatureURL>`, and fails closed unless it exits 0.
    /// Production passes `/usr/bin/env` and `["minisign"]`; tests pass a stub.
    ///
    /// `timeout` is the bound on that run (`minisignTimeout` in production).
    /// `beforeBound` is a test hook passed to `runBoundedMinisignProcess`: it holds
    /// the bound until the child has reached a known point. Production passes none.
    internal static func verifyMinisignSignature(
        checksumsURL: URL,
        signatureURL: URL,
        executableURL: URL,
        leadingArguments: [String],
        timeout: Duration,
        beforeBound: (Process) -> Void = { _ in }
    ) throws {
        if minisignPublicKey.contains("PLACEHOLDER") {
            throw UpgradeError.signatureVerificationFailed(
                "minisign public key is a PLACEHOLDER — signature verification not yet active"
            )
        }

        let keyDir = signatureURL.deletingLastPathComponent()
        let keyURL = keyDir
            .appendingPathComponent("mootx01-minisign-pub-\(UUID().uuidString).pub")
        try stageMinisignPublicKey(at: keyURL)
        defer { try? FileManager.default.removeItem(at: keyURL) }

        let process = Process()
        process.executableURL = executableURL
        process.arguments = leadingArguments + [
            "-V",
            "-p", keyURL.path,
            "-m", checksumsURL.path,
            "-x", signatureURL.path,
        ]
        let stderrURL = keyDir
            .appendingPathComponent("mootx01-minisign-stderr-\(UUID().uuidString)")
        let stderrFD = open(stderrURL.path, O_CREAT | O_EXCL | O_WRONLY, mode_t(0o600))
        guard stderrFD >= 0 else {
            throw UpgradeError.signatureVerificationFailed("could not create minisign stderr capture")
        }
        let stderrHandle = FileHandle(fileDescriptor: stderrFD, closeOnDealloc: true)
        defer {
            try? stderrHandle.close()
            try? FileManager.default.removeItem(at: stderrURL)
        }
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = FileHandle.nullDevice
        process.standardError = stderrHandle

        do {
            try runBoundedMinisignProcess(process, timeout: timeout, beforeBound: beforeBound)
        } catch let error as UpgradeError {
            throw error
        } catch {
            throw UpgradeError.signatureVerificationFailed(minisignInstallHint)
        }
        if executableURL.path == "/usr/bin/env",
           process.terminationReason == .exit, process.terminationStatus == 127 {
            throw UpgradeError.signatureVerificationFailed(minisignInstallHint)
        }

        guard process.terminationStatus == 0 else {
            let stderr = (try? Data(contentsOf: stderrURL)) ?? Data()
            let detail = String(decoding: stderr, as: UTF8.self)
                .trimmingCharacters(in: .whitespacesAndNewlines)
            throw UpgradeError.signatureVerificationFailed(
                "minisign signature verification FAILED for checksums.txt"
                + (detail.isEmpty ? "" : ": \(detail)")
            )
        }
    }

    /// Stage the embedded minisign public key at `url` for `minisign -p`.
    ///
    /// The file is created exclusively (`O_CREAT | O_EXCL`) with mode 0600, so an
    /// existing regular file or symlink at `url` is never followed, overwritten,
    /// or removed. Open, write, and close failures throw
    /// `UpgradeError.signatureVerificationFailed` with staging context and native
    /// error detail. A write or close failure removes the file this call created.
    internal static func stageMinisignPublicKey(at url: URL) throws {
        let fd = open(url.path, O_CREAT | O_EXCL | O_WRONLY, mode_t(0o600))
        guard fd >= 0 else {
            let code = errno
            throw UpgradeError.signatureVerificationFailed(
                "could not stage minisign public key: \(String(cString: strerror(code)))")
        }
        let handle = FileHandle(fileDescriptor: fd, closeOnDealloc: true)
        do {
            try handle.write(contentsOf: Data(minisignPublicKey.utf8))
        } catch {
            try? handle.close()
            try? FileManager.default.removeItem(at: url)
            throw UpgradeError.signatureVerificationFailed(
                "could not stage minisign public key: \(error)")
        }
        do {
            try handle.close()
        } catch {
            try? FileManager.default.removeItem(at: url)
            throw UpgradeError.signatureVerificationFailed(
                "could not stage minisign public key: \(error)")
        }
    }
}
