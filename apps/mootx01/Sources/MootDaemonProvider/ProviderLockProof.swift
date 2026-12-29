import Foundation

/// Proof that the exclusive provider lock is held. Constructible only from a
/// live `ProviderLockHandle`, and valid only while that handle still holds
/// the lock — a weak back-reference ties the proof's life to the lock's, so
/// release (or handle deallocation) invalidates it.
public struct ProviderLockProof: Sendable {

    // Weak on purpose: the proof must never keep the lock alive, only
    // observe whether it still is.
    private weak var owner: ProviderLockHandle?

    internal init(owner: ProviderLockHandle) {
        self.owner = owner
    }

    /// Whether the originating handle still holds the lock.
    public var isLive: Bool {
        guard let owner else { return false }
        return !owner.isReleased
    }

    /// The layout context of the originating handle. A proof
    /// whose handle is gone answers `.proof` — fail-closed: a dead lock can
    /// never testify to a production layout.
    public var layoutContext: ProviderLayoutContext {
        owner?.layoutContext ?? .proof
    }

    /// Refuse unless the lock is still held.
    ///
    /// - Throws: `DaemonProviderError.lockUnavailable` for a stale proof —
    ///   the caller no longer holds the serialization it is claiming.
    public func validate() throws {
        guard isLive else { throw DaemonProviderError.lockUnavailable }
    }
}
