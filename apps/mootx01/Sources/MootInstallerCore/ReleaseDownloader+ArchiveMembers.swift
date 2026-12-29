// ReleaseDownloader+ArchiveMembers.swift
//
// Lists a tarball's members with tar and refuses unsafe ones.

import Foundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

extension ReleaseDownloader {

    /// Run `tar -tf` to list all members and reject the archive when any member
    /// has an absolute path or `..` traversal component. Called between checksum
    /// verification and `tar -xzf` so a malformed archive is refused before any
    /// bytes land on the filesystem.
    ///
    /// **Pipe-drain deadlock prevention:** stdout (on the calling thread) and stderr
    /// (on a global queue: the caller's QoS on Darwin, .default on Linux) are drained to EOF BEFORE `waitUntilExitByPolling()`
    /// is called. Without this, a tar listing large enough to fill the OS pipe buffer (~64 KiB) causes a
    /// deadlock: tar blocks in write(2) while the parent waits for it to exit,
    /// and neither can proceed. Archive sizes are caller-influenced — any valid
    /// archive that passes checksum verification can trigger the overflow.
    ///
    /// Public and static: `mootx01 models install` refuses an unsafe model
    /// tarball with the same rule, and `ReleaseDownloaderLargeArchiveTests` drives the
    /// pipe-buffer stress test without a full GitHub download fixture.
    public static func validateTarballMembers(tarballURL: URL) throws {
        let listing = try tarListing(arguments: ["-tf", tarballURL.path], tarballURL: tarballURL)
        for member in listing.components(separatedBy: .newlines) where !member.isEmpty {
            if let reason = ReleaseDownloader.unsafeMemberReason(member) {
                throw UpgradeError.extractionFailed(
                    "archive \(tarballURL.lastPathComponent): \(reason)"
                )
            }
        }
    }

    /// - Throws: `UpgradeError.extractionFailed` naming the first other member.
    public static func validateRegularMembers(tarballURL: URL) throws {
        let listing = try tarListing(arguments: ["-tvf", tarballURL.path], tarballURL: tarballURL)
        for line in listing.components(separatedBy: .newlines) where !line.isEmpty {
            guard let type = line.first, type == "-" || type == "d" else {
                throw UpgradeError.extractionFailed(
                    "archive \(tarballURL.lastPathComponent): a member is not a regular file or directory: \(line.debugDescription)")
            }
        }
    }

    static func tarListing(arguments: [String], tarballURL: URL) throws -> String {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/tar")
        process.arguments = arguments

        let outPipe = Pipe()
        let errPipe = Pipe()
        process.standardOutput = outPipe
        process.standardError  = errPipe

        try process.run()

        // Drain both pipes concurrently before waiting for process exit.
        //
        // _ErrTransport is @unchecked Sendable because the DispatchSemaphore
        // provides the happens-before relationship: errDone.wait() completes before
        // any read of `captured`, so there is no data race despite the cross-thread
        // write followed by a cross-thread read.
        final class _ErrTransport: @unchecked Sendable { var captured = Data() }
        let errTransport = _ErrTransport()
        let errDone = DispatchSemaphore(value: 0)
        // The stderr drain runs at the calling thread's QoS: the caller blocks on
        // errDone, and a semaphore lends no QoS boost, so a lower-QoS drain can be
        // scheduled late under load and delay the wait. Keeping the caller's QoS
        // removes that priority inversion; it does not bound the wait. On Linux,
        // which has no QoS, the drain uses .default.
        #if canImport(Darwin)
        let drainQoS = DispatchQoS.QoSClass(rawValue: qos_class_self()) ?? .default
        #else
        let drainQoS = DispatchQoS.QoSClass.default
        #endif
        DispatchQueue.global(qos: drainQoS).async {
            errTransport.captured = errPipe.fileHandleForReading.readDataToEndOfFile()
            errDone.signal()
        }

        // Read stdout to EOF on the current thread while the stderr drain runs
        // beside it. readDataToEndOfFile() returns once tar closes the write
        // end of the pipe (on process exit), so neither pipe ever fills.
        let outputData = outPipe.fileHandleForReading.readDataToEndOfFile()

        // Join stderr drain, then wait for process exit. Order is critical:
        // drain BOTH pipes first, then waitUntilExitByPolling() — never the reverse.
        errDone.wait()
        process.waitUntilExitByPolling()

        guard process.terminationStatus == 0 else {
            let stderrText = String(decoding: errTransport.captured, as: UTF8.self)
                .trimmingCharacters(in: .whitespacesAndNewlines)
            throw UpgradeError.extractionFailed(
                "tar \(arguments[0]) failed for \(tarballURL.lastPathComponent) (status \(process.terminationStatus))"
                + (stderrText.isEmpty ? "" : ": \(stderrText)")
            )
        }
        return String(decoding: outputData, as: UTF8.self)
    }
}
