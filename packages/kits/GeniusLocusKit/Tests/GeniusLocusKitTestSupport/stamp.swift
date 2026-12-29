import GeniusLocusKit
import PersistenceKit

package func stamp(_ key: String, in storage: any Storage) async throws -> String? {
    let rows = try await storage.rowStore.query(table: EstatePreferenceTable.tableName,
        where: .eq(Column(table: EstatePreferenceTable.tableName, name: "key"), .text(key)))
    guard case .text(let value)? = rows.first?.values["updated_at"] else { return nil }
    return value
}
