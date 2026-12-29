import Foundation
import PersistenceKit

extension GrantStore {
    /// Fetch a grant by id, or `nil` if absent. A storage read error is
    /// rethrown, never read as absent or live: a backend that cannot decode a
    /// stored value (a `revoked_at` the PostgreSQL or SQLite reader refuses)
    /// raises `StorageError.corruptStoredValue` here (GENIUSLOCUSKIT_SPEC I-9a).
    ///
    /// The id matches either stored spelling (LOCUSKIT_SPEC § ID binding), so
    /// one grant can answer with two rows. The answer is then
    /// the stricter one: a revoked copy if any copy is revoked, otherwise the
    /// copy with the smallest remaining budget.
    public func get(id: UUID) async throws -> StoredGrant? {
        let rows = try await storage.rowStore.query(
            table: "grants",
            where: .idEq(Column(table: "grants", name: "id"), id)
        )
        return Self.strictest(try await decoded(rows))
    }

    /// The stricter of the copies of one grant: a revoked one first, then the
    /// smallest remaining budget. Nil for no copy.
    static func strictest(_ copies: [StoredGrant]) -> StoredGrant? {
        copies.min { a, b in
            if (a.revokedAt != nil) != (b.revokedAt != nil) { return a.revokedAt != nil }
            return a.grant.inferenceRemainingBudget < b.grant.inferenceRemainingBudget
        }
    }
}
