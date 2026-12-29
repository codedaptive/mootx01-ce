// SQLiteBackend+RowKeys.swift
//
// The backend's row key derivation for writes.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// Derive the outbound `RowKey` for a just-written row from its column
    /// values, using the schema-declared primary key for `table` (its first
    /// column, then all its columns for a composite key; `"row_id"` when none
    /// is declared), so observers and replication
    /// announce the row under the key it is stored with.
    ///
    /// - A `.uuid` value is the key.
    /// - A `.text` value that is UUID text (`RowKeyDerivation.uuid(fromText:)`:
    ///   36 bytes, hyphenated; LOCUSKIT_SPEC B-7c) is its UUID, whatever the
    ///   key's shape.
    /// - Any other `.text` value on a single-column key derives its key by
    ///   `RowKeyDerivation.deterministicRowKey(from:)` (SHA-256), so a row with
    ///   a non-UUID text id has the same key on every spoke
    ///   (PERSISTENCEKIT_SPEC D-1).
    /// - An `.int` value on a single-column key declared `.int` derives its
    ///   key by `RowKeyDerivation.integerRowKey(_:)`.
    /// - Any other composite key derives its key from all its columns by
    ///   `RowKeyDerivation.compositeRowKey(primaryKey:values:)`.
    /// - Anything else gets a fresh random key.
    func extractRowKey(table: String, values: [String: TypedValue]) -> RowKey {
        let pkColumns = tableDeclarations[table]?.table.primaryKey ?? []
        let pkCol = pkColumns.first ?? "row_id"
        if let v = values[pkCol] {
            if case .uuid(let u) = v { return u }
            if case .text(let s) = v {
                if let u = RowKeyDerivation.uuid(fromText: s) { return u }
                if pkColumns.count == 1 {
                    return RowKeyDerivation.deterministicRowKey(from: s)
                }
            }
            if case .int(let i) = v, hasIntegerKey(table) { return RowKeyDerivation.integerRowKey(i) }
        }
        if pkColumns.count >= 2 {
            return RowKeyDerivation.compositeRowKey(primaryKey: pkColumns, values: values)
        }
        return UUID()
    }

    /// Decode a keyless row's identity without minting or deriving other text.
    func decodedRowID(_ value: TypedValue?) -> RowKey? {
        switch value {
        case .uuid(let key): return key
        case .text(let text): return RowKeyDerivation.uuid(fromText: text)
        default: return nil
        }
    }

    /// Resolve the first declared primary-key column, else a non-generated
    /// `row_id`. A regular declared `row_id` needs no probe; otherwise inspect
    /// this connection's physical table for each statement, without caching
    /// the result across DDL. `pragma_table_info` omits generated columns.
    func mutationKeyColumn(for table: String) throws -> String? {
        let declaration = tableDeclarations[table]?.table
        if let primaryKey = declaration?.primaryKey.first { return primaryKey }
        if declaration?.columns.contains(where: { $0.name == "row_id" }) == true { return "row_id" }

        let stmt = try connection.prepare("SELECT 1 FROM pragma_table_info(?1) WHERE name = 'row_id'")
        defer { stmt.finalize() }
        try stmt.bind(.text(table), at: 1)
        return try stmt.step() ? "row_id" : nil
    }

    /// Whether `table`'s declared primary key is one `.int` column, whose
    /// integer cells key by `RowKeyDerivation.integerRowKey(_:)`.
    func hasIntegerKey(_ table: String) -> Bool {
        guard let declaration = tableDeclarations[table]?.table else { return false }
        return RowKeyDerivation.isIntegerKey(primaryKey: declaration.primaryKey, columns: declaration.columns)
    }
}
