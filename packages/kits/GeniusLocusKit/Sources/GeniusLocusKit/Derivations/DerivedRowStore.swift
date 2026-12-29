import Foundation
import PersistenceKit

/// A self-delivered retraction must not delete the authoritative restricted copy.
struct DerivedRowStore: RowStore {
    let base: any RowStore
    let owner: DerivationSyncStorage
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle { try await base.insert(table: table, values: values) }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int { try await base.delete(table: table, where: predicate) }
    // Inbound rows pass through: their device-local drawer and kg_facts bits
    // are recomputed below this wrapper, at LocusKit's inbound seam
    // (`InboundSyncStorage`, inside `SensitivityFilteredStorage`).
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        guard DerivationSyncStorage.derivedTables.contains(table) || table == "drawers" else { return try await base.deleteSync(table: table, where: predicate) }
        let rows = try await base.query(table: table, where: predicate, orderBy: [], limit: nil, offset: nil)
        let key = table == "kg_fact_canonical_values" ? "fact_id" : "id"
        var deleted = 0
        for row in rows {
            guard !(try await owner.preserveRetractedRow(table: table, values: row.values, rows: base)), let id = row[key] else { continue }
            deleted += try await base.deleteSync(table: table, where: .eq(Column(table: table, name: key), id))
        }
        return deleted
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { try await base.count(table: table, where: predicate) }
    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        try await base.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }
}
