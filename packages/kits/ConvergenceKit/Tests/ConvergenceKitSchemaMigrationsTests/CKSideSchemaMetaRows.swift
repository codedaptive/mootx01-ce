import Foundation
import PersistenceKit

enum CKSideSchemaMetaRows {

    static func read(_ storage: any Storage, table: String, columns: [String]) async throws -> [[String: TypedValue]] {
        try await storage.rowStore.query(
            table: table, where: nil, orderBy: [], limit: nil, offset: nil, columns: columns
        )
        .map { row in Dictionary(uniqueKeysWithValues: columns.map { ($0, row[$0] ?? .null) }) }
        .sorted { rendered($0) < rendered($1) }
    }

    private static func rendered(_ row: [String: TypedValue]) -> String {
        row.keys.sorted().map { "\($0)=\(row[$0] ?? .null)" }.joined(separator: ";")
    }
}
