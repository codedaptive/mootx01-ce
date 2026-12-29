import PersistenceKit

extension DrawerStore {
    static func storedRowIsUndecodable(where predicate: StoragePredicate, rows: any RowStore) async throws -> Bool? {
        let read = try await rows.querySkipCorrupt(
            table: "drawers", where: predicate, orderBy: [], limit: 1, offset: nil, columns: nil)
        return try undecodableVerdict(
            skipped: read.skipped, first: read.rows.first.map { row in Result { try drawerFromRow(row) } })
    }
}
