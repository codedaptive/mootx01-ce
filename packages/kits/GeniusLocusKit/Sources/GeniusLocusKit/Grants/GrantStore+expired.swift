import Foundation

extension GrantStore {
    /// Every non-revoked grant whose lifetime has expired strictly
    /// before `now`. Lifetime is a sum type held in JSON, so the
    /// filter is evaluated in Swift after load rather than in SQL.
    public func expired(before now: Date) async throws -> [Grant] {
        try await active().filter { grant in
            guard let expiry = grant.lifetime.expiry(issuedAt: grant.issuedAt) else { return false }
            return expiry < now
        }
    }
}
