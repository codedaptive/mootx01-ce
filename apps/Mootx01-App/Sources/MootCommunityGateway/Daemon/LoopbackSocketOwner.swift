// macOS-only, as FirstPartyDaemonAuthenticator is: iOS is embedded-only
// (EstatePlatformCapability.embeddedOnly) and has no resident provider.
#if os(macOS)
import Foundation

/// Lets a cancellation handler unblock a worker parked in a blocking socket read.
///
/// A blocking `read` does not observe Swift task cancellation, so cancelling the
/// surrounding task would otherwise leave the worker parked until the deadline.
/// The handler calls `shutdownNow()`, which `shutdown()`s the registered
/// descriptor and makes the pending read return immediately.
///
/// The worker is the ONLY closer, and it unregisters before closing. That
/// ordering is what prevents the classic fd-reuse race: a cancellation arriving
/// after the close cannot shut down a descriptor number the kernel has since
/// handed to something else.
/// `internal`, not private, solely so the cancel-before-register latch can be
/// unit-tested directly. A Task-level race test cannot pin that ordering: it
/// also passes when cancellation happens to land after registration.
final class LoopbackSocketOwner: @unchecked Sendable {
    private let lock = NSLock()
    private var descriptor: Int32 = -1
    /// Latched under the same lock as `descriptor`.
    ///
    /// Without it there is a window: cancellation can fire BEFORE the worker
    /// registers, `shutdownNow` sees -1 and does nothing, and the worker then
    /// registers and runs the whole exchange for a task that is already
    /// cancelled. Latching lets `register` refuse.
    private var cancelled = false

    /// Register the descriptor, or refuse because cancellation already landed.
    ///
    /// - Returns: `false` when the exchange was cancelled before it began; the
    ///   worker must close and throw without connecting.
    func register(_ fd: Int32) -> Bool {
        lock.lock(); defer { lock.unlock() }
        guard !cancelled else { return false }
        descriptor = fd
        return true
    }

    /// Admit work after `connect`, or refuse when cancellation won the race.
    ///
    /// `shutdown()` on a registered but not-yet-connected socket can return
    /// `ENOTCONN` without preventing a later `connect`. This second gate closes
    /// that interval. Its lock ordering gives exactly two outcomes: either
    /// cancellation was already latched and the worker closes immediately, or
    /// this gate wins and a later cancellation sees a connected descriptor that
    /// `shutdown()` can reliably unblock.
    func connectionEstablished(_ fd: Int32) -> Bool {
        lock.lock(); defer { lock.unlock() }
        guard descriptor == fd, !cancelled else { return false }
        return true
    }

    func unregister() {
        lock.lock(); defer { lock.unlock() }
        descriptor = -1
    }

    func shutdownNow() {
        lock.lock(); defer { lock.unlock() }
        cancelled = true
        guard descriptor >= 0 else { return }
        shutdown(descriptor, SHUT_RDWR)
    }
}

#endif // os(macOS)
