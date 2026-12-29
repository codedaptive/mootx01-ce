import PersistenceKit

struct MigrationRecordingRows: RowStore {
    let base: any RowStore
    let recorder: MigrationRecordingStorage

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        recorder.record("insert:\(table)"); return try await base.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        recorder.record("upsert:\(table)"); return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        recorder.record("update:\(table)"); return try await base.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        recorder.record("delete:\(table)")
        if recorder.failingDeleteTable == table { throw StorageError.featureGated(feature: "delete fault") }
        return try await base.delete(table: table, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        recorder.record("insertSync:\(table)"); return try await base.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        recorder.record("upsertSync:\(table)"); return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        recorder.record("deleteSync:\(table)"); return try await base.deleteSync(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        recorder.record("query:\(table)"); return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        recorder.record("query:\(table)"); return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        recorder.record("querySkipCorrupt:\(table)"); return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        recorder.record("count:\(table)"); return try await base.count(table: table, where: predicate)
    }
    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        recorder.record("countGrouped:\(table)"); return try await base.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }
}
