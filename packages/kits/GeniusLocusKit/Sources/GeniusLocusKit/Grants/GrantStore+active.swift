import Foundation
import PersistenceKit

extension GrantStore {
    /// Every grant with no `revoked_at` set. A storage read error is
    /// rethrown, as in `get`.
    public func active() async throws -> [Grant] {
        let rows = try await storage.rowStore.query(
            table: "grants",
            where: .isNull(Column(table: "grants", name: "revoked_at"))
        )
        return try await decoded(rows).map(\.grant)
    }
}
