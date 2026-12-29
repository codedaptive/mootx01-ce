// InMemoryStateActor+DatasetTables.swift
//
// Dataset table operations on the state actor (called by InMemoryDatasetStore).

import Foundation
import PersistenceKit

extension InMemoryStateActor {

    // MARK: createDatasetTable

    /// Register a new dataset backing table in the in-memory state.
    ///
    /// Idempotent: if the table already exists (same name), the call is a
    /// no-op — matching `CREATE TABLE IF NOT EXISTS` SQLite semantics. This
    /// prevents a double-`createDataset` call from wiping existing rows.
    func createDatasetTable(_ decl: TableDeclaration) async {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        if state.tables[decl.name] == nil {
            state.tables[decl.name] = InMemoryTable(declaration: decl)
        }
    }

    // MARK: pkColumnForDatasetTable

    /// Return the declared primary-key column name for a dataset table, or nil
    /// when the table has no explicit PK (uses the synthetic UUID rowkey).
    ///
    /// Reads `TableDeclaration.primaryKey` — the same information that the
    /// SQLite backend recovers via `PRAGMA table_info`. Returns the first
    /// element when the PK list is non-empty (spec: dataset PKs are always
    /// single-column).
    func pkColumnForDatasetTable(_ tableName: String) -> String? {
        guard let t = state.tables[tableName] else { return nil }
        return t.declaration.primaryKey.first
    }

    /// Check the dataset projection and read matching full rows in one
    /// synchronous actor-isolated call, so a concurrent drop/create cannot
    /// change the table between the declaration check and the read.
    ///
    /// The caller validates identifiers before this call. Nil or empty columns
    /// skip discovery and the declaration check; an absent table has no declared
    /// set, so the row read supplies its not-found error.
    func queryDatasetRows(
        table tableName: String,
        where predicate: StoragePredicate?,
        columns: [String]?
    ) throws -> [StorageRow] {
        if let columns, !columns.isEmpty {
            try validateProjectedColumns(
                table: tableName,
                columns: columns,
                declared: state.tables[tableName]?.declaration.projectableColumnNames
            )
        }
        return try queryRows(
            table: tableName,
            where: predicate,
            orderBy: [],
            limit: nil,
            offset: nil,
            columns: nil
        )
    }

    // MARK: datasetColumnStats

    /// Compute per-column aggregate statistics for an in-memory dataset table.
    ///
    /// Linear scan over all rows. `distinctCount` is computed via a Set of
    /// `TypedValue`s (which has `Equatable` and `Hashable` conformance).
    /// `min` and `max` use `datasetSortCompare`, the dataset sort order of
    /// the PK pre-sort (PERSISTENCEKIT_SPEC I-26). `TypedValue.null` values
    /// are skipped from all aggregate computations (matching SQL COUNT / MIN
    /// / MAX behaviour).
    func datasetColumnStats(tableName: String, column: String) throws -> ColumnStats {
        guard let t = state.tables[tableName] else {
            throw StorageError.invalidQuery(detail: "columnStats: table \(tableName) not found")
        }
        var count: Int64 = 0
        var nullCount: Int64 = 0
        var seen: Set<TypedValue> = []
        var minVal: TypedValue = .null
        var maxVal: TypedValue = .null

        for row in t.rows.values {
            let v = row[column] ?? .null
            if case .null = v {
                nullCount += 1
            } else {
                count += 1
                seen.insert(v)
                // Update min
                if case .null = minVal {
                    minVal = v
                } else if datasetSortCompare(v, minVal) < 0 {
                    minVal = v
                }
                // Update max
                if case .null = maxVal {
                    maxVal = v
                } else if datasetSortCompare(maxVal, v) < 0 {
                    maxVal = v
                }
            }
        }
        return ColumnStats(
            count: count,
            distinctCount: Int64(seen.count),
            nullCount: nullCount,
            min: minVal,
            max: maxVal
        )
    }

    // MARK: dropDatasetTable

    /// Remove a dataset backing table from the in-memory state.
    ///
    /// No-op when the table does not exist — matching `DROP TABLE IF EXISTS`
    /// SQLite semantics.
    func dropDatasetTable(_ tableName: String) async {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        state.tables.removeValue(forKey: tableName)
    }
}
