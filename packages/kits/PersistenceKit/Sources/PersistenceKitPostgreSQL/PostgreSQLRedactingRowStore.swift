import PersistenceKit

final class PostgreSQLRedactingRowStore: RowStore, Sendable {
    let inner: any RowStore
    let forms: PostgresSecretForms

    init(inner: any RowStore, forms: PostgresSecretForms) {
        self.inner = inner
        self.forms = forms
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await withPostgresRedaction(forms) { try await inner.insert(table: table, values: values) }
    }

    @discardableResult
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await withPostgresRedaction(forms) {
            try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
    }

    @discardableResult
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await withPostgresRedaction(forms) { try await inner.update(table: table, values: values, where: predicate) }
    }

    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await withPostgresRedaction(forms) { try await inner.delete(table: table, where: predicate) }
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        try await withPostgresRedaction(forms) {
            try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await withPostgresRedaction(forms) { try await inner.count(table: table, where: predicate) }
    }

    func countGrouped(
        table: String, groupBy: GroupKey, where predicate: StoragePredicate?
    ) async throws -> [RowGroupCount] {
        try await withPostgresRedaction(forms) {
            try await inner.countGrouped(table: table, groupBy: groupBy, where: predicate)
        }
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?,
        columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        try await withPostgresRedaction(forms) {
            try await inner.querySkipCorrupt(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        try await withPostgresRedaction(forms) {
            try await inner.query(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await withPostgresRedaction(forms) { try await inner.insertSync(table: table, values: values) }
    }

    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await withPostgresRedaction(forms) {
            try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await withPostgresRedaction(forms) { try await inner.deleteSync(table: table, where: predicate) }
    }
}
