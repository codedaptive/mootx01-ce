// InMemoryTable.swift

import Foundation
import PersistenceKit
import SubstrateTypes

struct InMemoryTable: Sendable {
    /// The table's layout. A new declaration (addColumn and dropColumn build
    /// one) recomputes the indexed columns, so they follow its primary key and
    /// unique constraints, and the declared indexes survive the rebuild.
    var declaration: TableDeclaration {
        didSet { refreshIndexedColumns() }
    }
    /// The rows. Written only through `store`, `removeRow`, `backfill` and
    /// `dropStoredColumn`, which keep `keyIndex` exact.
    private(set) var rows: [InMemoryRowIdentity: [String: TypedValue]] = [:]
    /// The declared indexes registered on this table (`SchemaDeclaration.indices`
    /// and `.addIndex` hops): index name -> its columns. Kept by name so a
    /// `.dropIndex(name:)` can unregister one.
    private(set) var declaredIndexes: [String: [String]] = [:]
    /// Equality index over the indexed columns (`indexedColumns`), maintained
    /// from the materialised row at every site that writes `rows`. It lives in
    /// the table so the whole-state snapshots (a transaction rollback, a
    /// migration restore point) carry it with the rows it describes.
    private(set) var keyIndex: InMemoryKeyIndex

    /// A table with no rows. Its primary key and unique constraints are indexed
    /// from the start; declared indexes are registered afterwards.
    init(declaration: TableDeclaration) {
        self.declaration = declaration
        self.keyIndex = InMemoryKeyIndex(columns: Self.indexedColumns(declaration, declaredIndexes: [:]))
    }

    /// The columns the index covers: every primary-key column, every column of
    /// every unique constraint, and every column of every registered declared
    /// index. Each column of a composite key, constraint or index is indexed on
    /// its own. A partial index's predicate plays no part: indexing every row
    /// is a superset of the rows it names, and a lookup still runs the full
    /// predicate on each candidate.
    static func indexedColumns(_ declaration: TableDeclaration, declaredIndexes: [String: [String]]) -> Set<String> {
        var columns = Set(declaration.primaryKey)
        for constraint in declaration.uniqueConstraints { columns.formUnion(constraint) }
        for indexColumns in declaredIndexes.values { columns.formUnion(indexColumns) }
        return columns
    }

    /// Registers the declared index `name` over `columns`, replacing an earlier
    /// registration of that name. The index is rebuilt when the indexed-column
    /// set changes.
    mutating func registerIndex(name: String, columns: [String]) {
        guard declaredIndexes[name] != columns else { return }
        declaredIndexes[name] = columns
        refreshIndexedColumns()
    }

    /// Unregisters the declared index `name`, if this table holds it. The index
    /// is rebuilt when the indexed-column set changes.
    mutating func unregisterIndex(name: String) {
        guard declaredIndexes.removeValue(forKey: name) != nil else { return }
        refreshIndexedColumns()
    }

    /// Rebuilds the index from every row when the indexed-column set differs
    /// from the one it was built for; otherwise leaves it as it is.
    private mutating func refreshIndexedColumns() {
        let columns = Self.indexedColumns(declaration, declaredIndexes: declaredIndexes)
        guard columns != keyIndex.columns else { return }
        keyIndex.rebuild(columns: columns, rows: rows)
    }

    /// Writes `row` at `identity`. A row already held there is displaced: its
    /// index entries go out and the new row's come in, so an upsert or update
    /// that rewrites an indexed column is found under the new value.
    mutating func store(_ row: [String: TypedValue], at identity: InMemoryRowIdentity) {
        if let displaced = rows[identity] {
            keyIndex.remove(identity: identity, row: displaced)
        }
        rows[identity] = row
        keyIndex.add(identity: identity, row: row)
    }

    /// Removes the row held at `identity`, with its index entries.
    mutating func removeRow(at identity: InMemoryRowIdentity) {
        guard let removed = rows.removeValue(forKey: identity) else { return }
        keyIndex.remove(identity: identity, row: removed)
    }

    /// Sets `column` to `value` on every row (an addColumn backfill), then
    /// rebuilds the index when `column` is one it covers.
    mutating func backfill(column: String, value: TypedValue) {
        // Keys are collected first: `rows` is mutated in place below, and a
        // dictionary must not be mutated while it is iterated.
        for identity in Array(rows.keys) {
            rows[identity]?[column] = value
        }
        if keyIndex.columns.contains(column) {
            keyIndex.rebuild(columns: keyIndex.columns, rows: rows)
        }
    }

    /// Removes `column` from every row (a dropColumn), then rebuilds the index
    /// when `column` is one it covers. The indexed columns are unchanged, so
    /// dropping an indexed column leaves rows with no value for it and nothing
    /// findable through it, as a scan would find (an absent value compares as
    /// NULL).
    mutating func dropStoredColumn(_ column: String) {
        for identity in Array(rows.keys) {
            rows[identity]?.removeValue(forKey: column)
        }
        if keyIndex.columns.contains(column) {
            keyIndex.rebuild(columns: keyIndex.columns, rows: rows)
        }
    }
}
