/// Why an observation is `conflicted`.
public enum ConflictReason: String, Sendable, Equatable {
    /// Two or more simultaneous lock claims.
    case multipleLockClaims = "multiple-lock-claims"
    /// A live claim whose holder cannot be authenticated.
    case unprovenOwnership = "unproven-ownership"
    /// The descriptor names a different instance than the lock owner.
    case descriptorLockDisagreement = "descriptor-lock-disagreement"
    /// A lock claim whose process is gone — indeterminate shutdown.
    case indeterminateShutdown = "indeterminate-shutdown"
    /// Something unauthenticatable holds the port while state exists that a
    /// client might otherwise trust.
    case unverifiedPortHolder = "unverified-port-holder"
    /// Both mechanisms registered and no live authenticated owner to elect —
    /// ownership cannot be proved ("it becomes a hard stop if ...
    /// ownership cannot be proved").
    case dualRegistrationUnproven = "dual-registration-unproven"
    /// A live authenticated lock owner that NO registration mechanism
    /// accounts for. Its identity is proven but its launch state is not —
    /// `conflicted` covers descriptor/lock/LAUNCH disagreement, and a
    /// provider running outside every registration mechanism is exactly a
    /// launch-state disagreement.
    case unregisteredLockOwner = "unregistered-lock-owner"
    /// A descriptor is published but nothing holds the lock. A stale
    /// descriptor alone can never authenticate a replacement process.
    case descriptorWithoutOwner = "descriptor-without-owner"
}
