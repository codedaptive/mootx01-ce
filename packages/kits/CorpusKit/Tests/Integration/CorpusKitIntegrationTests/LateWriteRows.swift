import PersistenceKit
import Synchronization

struct LateWriteRows: RowStore {
    let inner: any RowStore
    let tables: LateWriteTables

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        tables.value.withLock { _ = $0.insert(table) }
        return try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        tables.value.withLock { _ = $0.insert(table) }
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}
