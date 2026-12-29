// InMemoryStateActor+RowKey.swift
//
// Row identity, announced change key and generated-column materialization.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    /// Resolve the storage identity for a row about to be written. Keyless and
    /// composite-key rows get unique slots so a shared row_id or first key column
    /// cannot merge rows; `changeKey` resolves the announced key independently.
    ///
    /// A single-column PK derives the identity's `RowKey` as follows; any other
    /// key, an `.int` one included, gets a random slot key below (its announced
    /// key is `changeKey`'s).
    /// For a `.uuid`-typed PK, the value itself is the key.
    /// For a `.text`-typed PK, the key is derived deterministically from the PK's
    /// content via `RowKeyDerivation.deterministicRowKey(from:)`. A random key here
    /// would give two storage instances (for example two federation spokes) writing
    /// the same logical row two unrelated keys, so ConvergenceKit's HLC-ordering
    /// gates, which are keyed by `RowKey`, would compare against mismatched entries.
    /// See `RowKeyDerivation.swift` for the rationale and the relationship to
    /// `Estate.deterministicUUID(from:)`.
    func resolveOrAllocateKey(declaration: TableDeclaration, values: [String: TypedValue]) -> InMemoryRowIdentity {
        if declaration.primaryKey.count == 1 {
            let pkName = declaration.primaryKey[0]
            if let pkValue = values[pkName] {
                if case .uuid(let u) = pkValue { return InMemoryRowIdentity(rowKey: u, primaryText: u.uuidString) }
                if case .text(let s) = pkValue {
                    return InMemoryRowIdentity(rowKey: RowKeyDerivation.deterministicRowKey(from: s), primaryText: s)
                }
            }
        }
        return InMemoryRowIdentity(rowKey: UUID(), primaryText: nil)
    }

    /// Resolve the announced key without changing the storage slot. The first
    /// declared column supplies a UUID/UUID-text key; a single TEXT key also
    /// derives other text deterministically, including after a key rewrite.
    /// A single key declared `.int` derives an `.int` value by
    /// `RowKeyDerivation.integerRowKey(_:)`. Any other composite key derives
    /// its key from all its columns by
    /// `RowKeyDerivation.compositeRowKey(primaryKey:values:)`; a single key
    /// that cannot decode reuses its per-row minted slot key. Keyless rows
    /// announce only a decoded row_id; callers supply an insert/handle mint if needed.
    func changeKey(
        declaration: TableDeclaration,
        values: [String: TypedValue],
        identity: InMemoryRowIdentity
    ) -> RowKey? {
        let primaryKey = declaration.primaryKey
        let column = primaryKey.first ?? "row_id"
        if case .uuid(let key) = values[column] { return key }
        if case .text(let text) = values[column] {
            if let key = RowKeyDerivation.uuid(fromText: text) { return key }
            if primaryKey.count == 1 {
                return RowKeyDerivation.deterministicRowKey(from: text)
            }
        }
        if case .int(let integer) = values[column],
           RowKeyDerivation.isIntegerKey(primaryKey: primaryKey, columns: declaration.columns) {
            return RowKeyDerivation.integerRowKey(integer)
        }
        if primaryKey.count >= 2 {
            return RowKeyDerivation.compositeRowKey(primaryKey: primaryKey, values: values)
        }
        return primaryKey.isEmpty ? nil : identity.rowKey
    }

    /// Materialize a table's generated columns into a row dict.
    /// Each generated column's expression is evaluated against the
    /// row's other values and the integer result is wrapped in the
    /// declared TypedValue case. This mirrors what SQLite and
    /// PostgreSQL compute in their STORED generated columns, so a
    /// query against any backend returns the same materialized
    /// value. Pure and static so it can run from insert, upsert,
    /// and update without touching actor state.
    static func materializeGenerated(
        _ declaration: TableDeclaration,
        _ row: [String: TypedValue]
    ) -> [String: TypedValue] {
        guard !declaration.generatedColumns.isEmpty else { return row }
        var out = row
        for gen in declaration.generatedColumns {
            let raw = gen.expression.evaluate(row)
            switch gen.type {
            case .bitmap: out[gen.name] = .bitmap(raw)
            case .bool:   out[gen.name] = .bool(raw != 0)
            default:      out[gen.name] = .int(raw)
            }
        }
        return out
    }
}
