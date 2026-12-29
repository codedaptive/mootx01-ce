// InMemoryDatasetStore.swift
//
// In-memory conformance for DatasetStore.
//
// Design notes:
//
//   TABLE STORAGE: dataset tables are stored in `InMemoryState.tables` under
//   their `ds_<uuid-no-hyphens>` names, alongside LocusKit schema tables.
//   A `TableDeclaration` is constructed from the `DatasetSchema` on creation:
//   `primaryKey` = [primaryKeyColumn] when declared, `[]` otherwise;
//   `uniqueConstraints` holds one single-column entry per unique index
//   declared (recorded only; see createDataset), no generatedColumns,
//   appendOnly = false.
//
//   COLUMN STATS: computed by a linear scan over all in-memory rows for the
//   given column, computing count, distinctCount, nullCount, min, max in Swift.
//   TypedValue Equatable conformance drives distinct-count via a Set; min and
//   max use the dataset sort order.
//
//   ORDERING / COLLATION: sorting and predicates both use UTF-8 byte order
//   for text (SQLite BINARY collation):
//     • `datasetSortCompare` (PersistenceKit core, PERSISTENCEKIT_SPEC I-26):
//       PK pre-sort, `queryRows` ORDER BY and columnStats min/max. A total
//       order (NaN last, a fixed type rank), shared with the other backends.
//     • `PredicateEvaluator`: eq/neq/lt/lte/gt/gte/in compare scalar ints and
//       floats by exact numeric value; NULL or scalar NaN makes a comparison
//       UNKNOWN. In `in`, a match wins over UNKNOWN; an empty list is FALSE.
//       Other pairs use `TypedValueComparator.compare`.
//   Cross-backend text parity is verified by DatasetStoreTests
//   `binaryCollation_*`.
//
//   COLUMN VALIDATION: every user-supplied column name passes
//   `validateSQLIdentifier` before any table mutation. Same rule
//   as every other backend — one shared seam in PersistenceKit core.
//
//   NO BOOL STORED PROPERTIES: this file stores no Bool properties on any
//   entity — consistent with the schema-invariants rule.

import Foundation
import PersistenceKit

// MARK: - InMemoryDatasetStore

/// In-memory conformance for `DatasetStore`.
///
/// Holds a reference to `InMemoryStateActor` (the actor that serialises all
/// in-memory state mutations). Used in tests and rapid-iteration environments;
/// not persisted across process runs. Mirrors the Swift API surface of
/// `SQLiteDatasetStore`.
final class InMemoryDatasetStore: DatasetStore, Sendable {
    let stateActor: InMemoryStateActor

    init(stateActor: InMemoryStateActor) {
        self.stateActor = stateActor
    }

    // MARK: - createDataset

    func createDataset(
        id: UUID,
        schema: DatasetSchema,
        indexes: [DatasetIndexDeclaration]
    ) async throws {
        // Validate all user-supplied column names before touching state.
        for col in schema.columns {
            try validateSQLIdentifier(col.name)
        }
        for idx in indexes {
            try validateSQLIdentifier(idx.column)
        }
        // A unique index is recorded in the table declaration's
        // `uniqueConstraints`. The table's equality index covers those columns
        // with the primary key (`InMemoryTable.indexedColumns`), so a query,
        // count, update or delete by one of them reaches the matching rows
        // without a scan. Uniqueness is not enforced: `insertRow` refuses only a
        // duplicate row identity (the primary key), so a repeated value in a
        // unique-indexed column is accepted. A non-unique dataset index is not
        // recorded and builds no index; a lookup on its column scans.
        let uniqueConstraints: [[String]] = indexes
            .filter { $0.unique }
            .map { [$0.column] }
        let pk: [String] = schema.primaryKeyColumn.map { [$0] } ?? []
        let decl = TableDeclaration(
            name: datasetTableName(id),
            columns: schema.columns,
            primaryKey: pk,
            uniqueConstraints: uniqueConstraints,
            generatedColumns: [],
            appendOnly: false
        )
        await stateActor.createDatasetTable(decl)
    }

    // MARK: - columnStats

    func columnStats(id: UUID, column: String) async throws -> ColumnStats {
        try validateSQLIdentifier(column)
        return try await stateActor.datasetColumnStats(
            tableName: datasetTableName(id),
            column: column
        )
    }

    // MARK: - dropDataset

    func dropDataset(id: UUID) async throws {
        await stateActor.dropDatasetTable(datasetTableName(id))
    }
}
