import Foundation

/// A grant as held in the store, paired with its revocation instant
/// (`nil` while active). Returned by `GrantStore.get` so callers can
/// observe revocation state alongside the grant.
public struct StoredGrant: Sendable {
    public let grant: Grant
    /// `nil` while active. A stored `revoked_at` that does not read as a
    /// date reads as revoked at 0001-01-01T00:00:00.000Z, never as `nil`.
    public let revokedAt: Date?
}
