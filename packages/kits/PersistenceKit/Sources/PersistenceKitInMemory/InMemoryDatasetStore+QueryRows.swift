// InMemoryDatasetStore+QueryRows.swift
//
// `DatasetStore.queryRows` on InMemory.

import Foundation
import PersistenceKit

extension InMemoryDatasetStore {
    func queryRows(
        id: UUID,
        predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?
    ) async throws -> [StorageRow] {
        let tableName = datasetTableName(id)
        // For a non-empty projection, check identifier syntax first (S-190,
        // contract C2), before looking up the dataset. The actor call below
        // then discovers the stored declaration, checks the names against it,
        // and reads rows: an undeclared name fails as `undeclaredColumn` (S-190)
        // rather than being dropped. An empty or nil list is a full read (S-171)
        // and skips both checks. An absent table has no declared set (nil), so
        // the declared-set check passes and the row read supplies the error.
        if let columns, !columns.isEmpty {
            try validateProjectedColumns(table: tableName, columns: columns, declared: nil)
        }
        // Check the declaration and filter rows in one isolated call so a
        // concurrent drop/create cannot slip between the check and the read.
        // Sort, paginate and project the returned snapshot
        // here: ORDER BY uses the dataset sort order (PERSISTENCEKIT_SPEC
        // I-26), rather than the RowStore
        // comparator, so NaN and mixed-type columns order the same in both
        // ports. Projection comes last so ORDER BY can name an unprojected
        // column, as in SQL.
        var matched = try await stateActor.queryDatasetRows(
            table: tableName,
            where: predicate,
            columns: columns
        ).map(\.values)
        if !orderBy.isEmpty {
            matched.sort { lhs, rhs in
                for clause in orderBy {
                    let c = datasetSortCompare(lhs[clause.column.name] ?? .null,
                                               rhs[clause.column.name] ?? .null)
                    if c != 0 { return clause.direction == .ascending ? c < 0 : c > 0 }
                }
                return false
            }
        }
        if let off = offset, off > 0 { matched = Array(matched.dropFirst(off)) }
        // A negative limit means no limit, as SQLite reads `LIMIT -1` (the
        // SQLite dataset store passes the limit through); `prefix` would trap.
        if let lim = limit, lim >= 0 { matched = Array(matched.prefix(lim)) }
        // nil and an empty list are both a full read (S-171). Every name in a
        // non-empty list was checked above to be a declared column, so the
        // filter only narrows each row to the requested columns.
        let projected: Set<String>? = columns.flatMap { $0.isEmpty ? nil : Set($0) }
        return matched.map { row in
            guard let projected else { return StorageRow(values: row) }
            return StorageRow(values: row.filter { projected.contains($0.key) })
        }
    }
}
