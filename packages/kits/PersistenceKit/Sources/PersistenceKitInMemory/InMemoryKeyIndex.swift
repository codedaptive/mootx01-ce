// InMemoryKeyIndex.swift

import Foundation
import PersistenceKit
import SubstrateTypes

/// Per-column equality index over a table's indexed columns: its primary key,
/// its unique constraints and its registered declared indexes (see
/// `InMemoryTable.indexedColumns`). A query, count, update or delete whose
/// predicate has a shape `candidates` answers, and an upsert's conflict lookup,
/// reach the rows holding a value without running on every row. Each column of
/// a composite key or index is indexed on its own (a lookup by the second
/// column of `(term, item_id)` needs that column's index).
///
/// Maps column name -> normalised key bytes -> the identities of the rows
/// holding that value. Only `.text` and `.uuid` values are indexed (see
/// `keyBytes`); a row whose indexed column holds anything else, or nothing, has
/// no entry for that column and is reachable only by a scan.
struct InMemoryKeyIndex: Sendable {
    /// The columns this index covers.
    private(set) var columns: Set<String>
    private var byColumn: [String: [[UInt8]: Set<InMemoryRowIdentity>]] = [:]

    /// An empty index over `columns`.
    init(columns: Set<String>) {
        self.columns = columns
    }

    /// The index key for a value: its UTF-8 bytes, with a `.uuid` as its
    /// uppercase hyphenated text (`uuidString`), the text SQLite stores for it.
    /// This is the equivalence `TypedValueComparator` applies to a `.text` /
    /// `.uuid` pair, and to two `.text` values by bytes, so a value and a row
    /// value compare equal exactly when their keys are equal.
    ///
    /// The key is `[UInt8]`, never `String`: `String ==` is Unicode canonical
    /// equivalence, which would join a precomposed and a decomposed spelling
    /// the byte comparison keeps apart. Any other case is not indexed. A
    /// `.null` operand has no key: under the evaluator's three-valued logic a
    /// comparison with NULL is UNKNOWN, and the predicate scans, which keeps
    /// the evaluator the single place that decides what NULL matches.
    static func keyBytes(_ value: TypedValue) -> [UInt8]? {
        switch value {
        case .text(let s): return Array(s.utf8)
        case .uuid(let u): return Array(u.uuidString.utf8)
        default: return nil
        }
    }

    /// Records `row`, held at `identity`, under each indexed column it has an
    /// indexable value for.
    mutating func add(identity: InMemoryRowIdentity, row: [String: TypedValue]) {
        for column in columns {
            guard let bytes = row[column].flatMap(Self.keyBytes) else { continue }
            byColumn[column, default: [:]][bytes, default: []].insert(identity)
        }
    }

    /// Forgets `row`, held at `identity`. `row` must be the row as it was when
    /// it was added. An emptied value or column entry is pruned, so the index
    /// never outgrows the rows.
    mutating func remove(identity: InMemoryRowIdentity, row: [String: TypedValue]) {
        for column in columns {
            guard let bytes = row[column].flatMap(Self.keyBytes) else { continue }
            byColumn[column]?[bytes]?.remove(identity)
            if byColumn[column]?[bytes]?.isEmpty == true { byColumn[column]?.removeValue(forKey: bytes) }
            if byColumn[column]?.isEmpty == true { byColumn.removeValue(forKey: column) }
        }
    }

    /// Rebuilds over `columns` from `rows`, for a change to the indexed-column
    /// set or one that rewrites the stored values of many rows at once (a
    /// column backfill or drop).
    mutating func rebuild(columns: Set<String>, rows: [InMemoryRowIdentity: [String: TypedValue]]) {
        self.columns = columns
        byColumn.removeAll()
        for (identity, row) in rows { add(identity: identity, row: row) }
    }

    /// The identities of the rows that can satisfy `predicate`, or nil when the
    /// predicate has no shape the index answers and the caller must scan.
    ///
    /// The result is a superset of the matches: the caller still evaluates the
    /// full predicate on each candidate. Answerable shapes:
    /// - `.eq(column, .text | .uuid)` on an indexed column: the rows holding
    ///   that value.
    /// - `.in(column, values)` on an indexed column with every member `.text`
    ///   or `.uuid`: the union of the members' rows (an empty list: no rows).
    /// - `.literal(p)`: what `p` yields (the wrapper only changes SQL rendering).
    /// - `.and(ps)`: what the first conjunct that yields candidates yields,
    ///   nested conjunctions included; the full evaluation checks the rest.
    ///
    /// Anything else, including `.or`, `.not`, `.neq`, an ordering, a null
    /// test, `.like`, a bitmask test and an `.eq` or `.in` with a `.null` or
    /// `.int` operand, returns nil, and the caller scans. A row whose indexed
    /// column is NULL or absent has no key under that column, so no answer
    /// for that column includes it, and none should: an `.eq` on that column
    /// is UNKNOWN for the row, an `.in` is UNKNOWN over a non-empty list and
    /// FALSE over an empty one, and an `.and` answered by either is never
    /// TRUE. `.or` is not answered: a union over its branches would need
    /// every branch answerable, so it scans.
    func candidates(predicate: StoragePredicate) -> Set<InMemoryRowIdentity>? {
        switch predicate {
        case .eq(let column, let value) where columns.contains(column.name):
            guard let bytes = Self.keyBytes(value) else { return nil }
            return rows(column: column.name, bytes: bytes)
        case .in(let column, let values) where columns.contains(column.name):
            var found: Set<InMemoryRowIdentity> = []
            for value in values {
                // One member the index cannot answer sends the whole call to a
                // scan: the index must not hide that member's matches.
                guard let bytes = Self.keyBytes(value) else { return nil }
                found.formUnion(rows(column: column.name, bytes: bytes))
            }
            return found
        case .literal(let inner):
            return candidates(predicate: inner)
        case .and(let conjuncts):
            for conjunct in conjuncts {
                if let found = candidates(predicate: conjunct) { return found }
            }
            return nil
        default:
            return nil
        }
    }

    /// The candidates for an upsert's conflict lookup, or nil when the caller
    /// must scan: the rows holding the written value of the first column of
    /// `conflictColumns`, in its order, that is indexed and whose written value
    /// is `.text` or `.uuid`. A superset of the conflicting rows: the caller
    /// still checks every conflict column on each.
    func conflictCandidates(
        conflictColumns: [String],
        values: [String: TypedValue]
    ) -> Set<InMemoryRowIdentity>? {
        for column in conflictColumns where columns.contains(column) {
            guard let bytes = values[column].flatMap(Self.keyBytes) else { continue }
            return rows(column: column, bytes: bytes)
        }
        return nil
    }

    /// The rows holding `bytes` in `column`, empty when none do.
    private func rows(column: String, bytes: [UInt8]) -> Set<InMemoryRowIdentity> {
        byColumn[column]?[bytes] ?? []
    }
}
