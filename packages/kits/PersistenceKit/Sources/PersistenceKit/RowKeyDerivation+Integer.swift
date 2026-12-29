// RowKeyDerivation+Integer.swift
//
// Deterministic `RowKey` minting for a primary key of exactly one column
// declared `.int`. Every backend announces such a row under this key, so two
// stores writing the same integer key agree on it across insert, update and
// delete.
//
// Encoding v1, the cross-port contract (the Rust twin `integer_row_key` in
// `persistence_kit` must produce identical bytes; `sharedVectorIntegerRowKey`
// pins them):
//   input = "PersistenceKit.integerRowKey.v1" || 0x00 || Int64 big-endian
//   key   = the first 16 bytes of SHA-256(input), version nibble 5 and
//           variant bits 10, as `rowKey(fromDigest:)` sets them.
//
// The gate is the declared column type, never the storage or server type:
// SQLite stores `.bool` as INTEGER and PostgreSQL stores `.bitmap` as INT8,
// and neither keys by integer.

import Foundation

extension RowKeyDerivation {

    /// The `RowKey` for a row whose single `.int` primary-key column holds
    /// `value`.
    public static func integerRowKey(_ value: Int64) -> RowKey {
        let input = Array("PersistenceKit.integerRowKey.v1".utf8) + [0x00]
            + withUnsafeBytes(of: value.bigEndian) { Array($0) }
        return rowKey(fromDigest: SHA256.hash(input))
    }

    /// True when `primaryKey` is exactly one column and `columns` declares
    /// that column `.int`: the rows whose integer key value is announced by
    /// `integerRowKey(_:)`.
    package static func isIntegerKey(primaryKey: [String], columns: [ColumnDeclaration]) -> Bool {
        primaryKey.count == 1 && columns.contains { $0.name == primaryKey[0] && $0.type == .int }
    }
}
