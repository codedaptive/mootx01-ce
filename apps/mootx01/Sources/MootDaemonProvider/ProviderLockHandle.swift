import Foundation

/// The held exclusive provider lock. A class so release is tied to object
/// lifetime: dropping the last reference closes the descriptor, which
/// releases the `flock`. `@unchecked Sendable` because the only mutable state
/// is the close-once flag, guarded by `NSLock`.
public final class ProviderLockHandle: @unchecked Sendable {

    private let fileDescriptor: Int32
    private let closeOnce = NSLock()
    private var released = false

    /// Which layout produced this lock. Immutable after
    /// acquisition; every proof vended from the handle carries it.
    public let layoutContext: ProviderLayoutContext

    internal init(fileDescriptor: Int32, layoutContext: ProviderLayoutContext) {
        self.fileDescriptor = fileDescriptor
        self.layoutContext = layoutContext
    }

    /// The proof token the rest of the pipeline demands. Only a live handle
    /// vends one, and the proof stays valid ONLY while this handle holds the
    /// lock: releasing the handle (or dropping the last reference) invalidates
    /// every outstanding proof, so a stale proof cannot license a mint, a
    /// generation write, or a publication after the lock is gone.
    /// Ordering is enforced at every consumption site through
    /// `ProviderLockProof.validate`.
    public var proof: ProviderLockProof { ProviderLockProof(owner: self) }

    /// Whether `release` has run (or the descriptor was closed by deinit).
    public var isReleased: Bool {
        closeOnce.lock()
        defer { closeOnce.unlock() }
        return released
    }

    /// Release the lock by closing the descriptor. Idempotent. Every proof
    /// vended from this handle becomes invalid at this moment.
    public func release() {
        closeOnce.lock()
        defer { closeOnce.unlock() }
        guard !released else { return }
        released = true
        close(fileDescriptor)
    }

    deinit { release() }
}
