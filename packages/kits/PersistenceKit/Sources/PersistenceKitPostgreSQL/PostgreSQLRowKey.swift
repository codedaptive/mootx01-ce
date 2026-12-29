// PostgreSQLRowKey.swift
//
// Row keys for row writes, RETURNING rows and dataset notifications.

import Foundation
import PersistenceKit

/// Key rules for row writes, RETURNING rows and dataset notifications (SPEC B-11).
enum PostgreSQLRowKey {
    /// Insert reads the first declared primary-key column, or `row_id` when no
    /// key is declared. UUID values and 36-byte hyphenated UUID text (either
    /// case) are keys; other single-key text derives a key; an `.int` value of
    /// a single key that `columns` declares `.int` derives one
    /// (`RowKeyDerivation.integerRowKey`); any other composite key derives one
    /// from all its columns (`RowKeyDerivation.compositeRowKey`); anything else
    /// mints one. Upsert uses this unless a keyless hit needs the stored
    /// pre-write row_id: an undecodable stored value suppresses its change and
    /// the handle alone carries a fresh mint (SPEC B-11, S-76).
    static func inserted(
        primaryKey: [String], columns: [ColumnDeclaration], values: [String: TypedValue]
    ) -> RowKey {
        let column = primaryKey.first ?? "row_id"
        if let value = values[column] {
            if case .uuid(let key) = value { return key }
            if case .text(let text) = value {
                if let key = RowKeyDerivation.uuid(fromText: text) { return key }
                if primaryKey.count == 1 {
                    return RowKeyDerivation.deterministicRowKey(from: text)
                }
            }
            if case .int(let integer) = value,
               RowKeyDerivation.isIntegerKey(primaryKey: primaryKey, columns: columns) {
                return RowKeyDerivation.integerRowKey(integer)
            }
        }
        if primaryKey.count >= 2 {
            return RowKeyDerivation.compositeRowKey(primaryKey: primaryKey, values: values)
        }
        return UUID()
    }

    /// A RETURNING key cell's key: a UUID; an `.int` on a single key that
    /// `columns` declares `.int` (`RowKeyDerivation.integerRowKey`); non-empty
    /// text derived on a single key, else UUID text only; nil otherwise.
    static func returned(primaryKey: [String], columns: [ColumnDeclaration], value: TypedValue) -> RowKey? {
        if case .uuid(let key) = value { return key }
        if case .int(let integer) = value,
           RowKeyDerivation.isIntegerKey(primaryKey: primaryKey, columns: columns) {
            return RowKeyDerivation.integerRowKey(integer)
        }
        guard case .text(let text) = value, !text.isEmpty else { return nil }
        if primaryKey.count == 1 {
            return RowKeyDerivation.deterministicRowKey(from: text)
        }
        return RowKeyDerivation.uuid(fromText: text)
    }

    static func datasetRow(rowID: TypedValue?) -> RowKey {
        if case .uuid(let key) = rowID { return key }
        if case .text(let text) = rowID, let key = RowKeyDerivation.uuid(fromText: text) {
            return key
        }
        return UUID()
    }
}
