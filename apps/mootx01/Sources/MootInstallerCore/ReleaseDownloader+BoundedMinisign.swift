// ReleaseDownloader+BoundedMinisign.swift
//
// The time bounds on a minisign run, its install hint, and the bounded runner.

import Foundation
#if canImport(Darwin)
import Darwin
#else
import Glibc
#endif

extension ReleaseDownloader {

    /// The bound on one `minisign -V` run: 30 seconds. A run that has not exited
    /// by then is killed and the verification fails closed. Rust twin:
    /// `MINISIGN_TIMEOUT` in `apps/mootx01/rust/src/core/release/minisign_constants.rs`. Both ports
    /// use this one value.
    static let minisignTimeout: Duration = .seconds(30)

    /// Maximum wait for a killed minisign child to be reaped: 2 seconds.
    /// Verification fails closed even when the termination handler misses this grace.
    static let minisignReapGrace: Duration = .seconds(2)

    /// The message for an absent minisign, byte-identical in both ports. Rust
    /// twin: `MINISIGN_INSTALL_HINT` in `apps/mootx01/rust/src/core/release/minisign_constants.rs`.
    static let minisignInstallHint =
        "minisign is required for release signature verification but was not found. "
        + "Install minisign: Debian/Ubuntu: apt-get install minisign | Arch: pacman -S minisign | "
        + "Fedora: dnf install minisign | Homebrew: brew install minisign | "
        + "Source: https://github.com/jedisct1/minisign"

    /// Runs a minisign-related child within `timeout`, then kills and waits at
    /// most `minisignReapGrace` on expiry. Launch errors propagate; expiry always
    /// throws the fail-closed verification error, even if the child exits during grace.
    /// `beforeBound` runs once after a successful launch and before the bound starts, so
    /// a test can hold the bound until the child reaches a known point; production passes none.
    internal static func runBoundedMinisignProcess(
        _ process: Process, timeout: Duration, beforeBound: (Process) -> Void = { _ in }
    ) throws {
        func nanoseconds(for duration: Duration) throws -> Int {
            let components = duration.components
            let (seconds, secondsOverflow) = components.seconds
                .multipliedReportingOverflow(by: 1_000_000_000)
            let (total, totalOverflow) = seconds
                .addingReportingOverflow(components.attoseconds / 1_000_000_000)
            guard duration >= .zero, !secondsOverflow, !totalOverflow,
                  let nanoseconds = Int(exactly: total) else {
                throw UpgradeError.signatureVerificationFailed(
                    "minisign process timeout is outside the supported range")
            }
            return nanoseconds
        }

        let timeoutNanoseconds = try nanoseconds(for: timeout)
        let graceNanoseconds = try nanoseconds(for: minisignReapGrace)
        // Both bounds fit Int nanoseconds; division preserves the injected bound's whole ms.
        let timeoutMilliseconds = timeoutNanoseconds / 1_000_000
        let finished = DispatchSemaphore(value: 0)
        process.terminationHandler = { _ in finished.signal() }
        try process.run()
        beforeBound(process)
        if finished.wait(timeout: .now() + .nanoseconds(timeoutNanoseconds)) == .timedOut {
            kill(process.processIdentifier, SIGKILL)
            _ = finished.wait(timeout: .now() + .nanoseconds(graceNanoseconds))
            throw UpgradeError.signatureVerificationFailed(
                "minisign -V verification timed out after \(timeoutMilliseconds) ms and was killed; release signature not verified")
        }
    }
}
