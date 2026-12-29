import Foundation
import PersistenceKit

extension GrantStore {
    /// Mark a grant revoked at the supplied instant, and report whether this
    /// call wrote the revocation. The write matches only a row whose
    /// `revoked_at` is NULL, so a second revoke keeps the first revocation
    /// instant and returns `false`; a non-NULL value that does not read
    /// already reads as revoked (I-9a), is left in place, and also returns
    /// `false`. Returns `false` if the grant is absent (best-effort clawback
    /// does not fault). Reads no column of the grant, so a grant with a value
    /// that does not decode is still revoked. Whether it wrote is the
    /// conditional update's own affected-row count, so of two revokes of one
    /// grant in flight together only the one whose update matched the
    /// pending row returns `true` (and `revokeGrant` audits once).
    @discardableResult
    public func revoke(id: UUID, at now: Date) async throws -> Bool {
        let pending: StoragePredicate = .and([
            .idEq(Column(table: "grants", name: "id"), id),
            .isNull(Column(table: "grants", name: "revoked_at")),
        ])
        let written = try await storage.rowStore.update(
            table: "grants",
            values: ["revoked_at": .timestamp(now)],
            where: pending
        )
        return written > 0
    }
}
