import PersistenceKit

/// The rows of `table`, or none when the table does not exist yet. Read on the unfaulted base.
public func rowsIfPresent(_ storage: any Storage, table: String) async throws -> [StorageRow] {
    guard try await storage.tableExists(table) else { return [] }
    return try await storage.rowStore.query(table: table, where: nil, orderBy: [], limit: nil, offset: nil)
}
