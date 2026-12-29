import Foundation
import PersistenceKit

final class PostgreSQLRedactingDatasetStore: DatasetStore, Sendable {
    let inner: any DatasetStore
    let forms: PostgresSecretForms

    init(inner: any DatasetStore, forms: PostgresSecretForms) {
        self.inner = inner
        self.forms = forms
    }

    func createDataset(id: UUID, schema: DatasetSchema, indexes: [DatasetIndexDeclaration]) async throws {
        try await withPostgresRedaction(forms) {
            try await inner.createDataset(id: id, schema: schema, indexes: indexes)
        }
    }

    func appendRows(id: UUID, rows: [[String: TypedValue]]) async throws {
        try await withPostgresRedaction(forms) { try await inner.appendRows(id: id, rows: rows) }
    }

    func queryRows(
        id: UUID, predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> [StorageRow] {
        try await withPostgresRedaction(forms) {
            try await inner.queryRows(
                id: id, predicate: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
    }

    func columnStats(id: UUID, column: String) async throws -> ColumnStats {
        try await withPostgresRedaction(forms) { try await inner.columnStats(id: id, column: column) }
    }

    func dropDataset(id: UUID) async throws {
        try await withPostgresRedaction(forms) { try await inner.dropDataset(id: id) }
    }
}
