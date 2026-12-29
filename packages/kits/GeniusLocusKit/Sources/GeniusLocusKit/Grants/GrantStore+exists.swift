import Foundation
import PersistenceKit

extension GrantStore {
    /// Whether a grant row with `id` exists, by a SQL count keyed on the id.
    /// Decodes no column, so it answers for a grant whose stored values do
    /// not read. `revokeGrant` uses it to report `grantNotFound` without
    /// reading the grant.
    public func exists(id: UUID) async throws -> Bool {
        try await storage.rowStore.count(
            table: "grants",
            where: .idEq(Column(table: "grants", name: "id"), id)
        ) > 0
    }
}
