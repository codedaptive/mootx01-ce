// HTTPReadSocketOwner.swift

import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

/// Lets cancellation unblock the first-party lane's blocking raw request read.
///
/// The dedicated read thread is the only code that unregisters the descriptor;
/// `serve` remains the only closer. A cancellation handler only calls `shutdown`,
/// so it cannot close an fd that the kernel has already reused. Cancellation is
/// latched to cover the interval before that thread registers.
final class HTTPReadSocketOwner: @unchecked Sendable {
    private let lock = NSLock()
    private var descriptor: Int32 = -1
    private var cancelled = false

    func register(_ fd: Int32) -> Bool {
        lock.lock(); defer { lock.unlock() }
        guard !cancelled else { return false }
        descriptor = fd
        return true
    }

    /// Atomically publish a completed read only if cancellation did not win.
    ///
    /// Cancellation can arrive after the final byte but before the read thread
    /// resumes its continuation. Clearing the descriptor and judging the latch
    /// under one lock prevents that cancelled request from reaching dispatch.
    func complete(_ fd: Int32) -> Bool {
        lock.lock(); defer { lock.unlock() }
        guard descriptor == fd else { return false }
        descriptor = -1
        return !cancelled
    }

    func shutdownNow() {
        lock.lock(); defer { lock.unlock() }
        cancelled = true
        guard descriptor >= 0 else { return }
        shutdown(descriptor, SHUT_RDWR)
    }
}
