// InMemoryStateActor+RowUpdateDelete.swift
//
// Row update and delete (called by InMemoryRowStore).

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func updateRows(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        try validateTextPredicate(table: table, predicate: predicate)
        guard let declaration = state.tables[table]?.declaration else {
            throw StorageError.invalidQuery(detail: "update: table \(table) not found")
        }
        if declaration.appendOnly {
            throw StorageError.appendOnlyViolation(table: table)
        }
        var count = 0
        var notifications: [TableChange] = []
        // The matches are collected before any row is written: the table is
        // changed in place (`state.tables[table]?.`), and a dictionary must not
        // be mutated while it is iterated.
        let matches = matchingRows(table: table, where: predicate)
        for (k, row) in matches {
            var merged = row
            for (col, v) in values { merged[col] = v }
            merged = Self.materializeGenerated(declaration, merged)
            // `store` moves the index entries from the old row to the merged
            // one: the update can rewrite an indexed column.
            state.tables[table]?.store(merged, at: k)
            // Announce the post-update key without moving the storage slot.
            // A keyless row with no decodable row_id still counts but emits nothing.
            if let key = changeKey(declaration: declaration, values: merged, identity: k) {
                // changedColumns compares the pre-update row with the merged result.
                let changed = Set(merged.keys.filter { row[$0] != merged[$0] })
                notifications.append(TableChange(
                    table: table, event: .update, rowKey: key, values: merged,
                    changedColumns: changed
                ))
            }
            count += 1
        }
        for n in notifications { await notify(n) }
        return count
    }

    func deleteRows(
        table: String,
        where predicate: StoragePredicate,
        origin: ChangeOrigin = .local
    ) async throws -> Int {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        try validateTextPredicate(table: table, predicate: predicate)
        guard let declaration = state.tables[table]?.declaration else {
            throw StorageError.invalidQuery(detail: "delete: table \(table) not found")
        }
        if declaration.appendOnly {
            throw StorageError.appendOnlyViolation(table: table)
        }
        var count = 0
        var notifications: [TableChange] = []
        // The rows to delete are found first and removed afterwards: the table
        // is changed in place (`state.tables[table]?.`), and a dictionary must
        // not be mutated while it is iterated.
        let matches = matchingRows(table: table, where: predicate)
        for (k, row) in matches {
            state.tables[table]?.removeRow(at: k)
            // A keyless row with no decodable row_id is deleted and counted
            // without a change. Composite keys need the row values as well as
            // the announced key, since their first column need not identify a row.
            if let key = changeKey(declaration: declaration, values: row, identity: k) {
                notifications.append(TableChange(
                    table: table, event: .delete, rowKey: key, values: row, origin: origin,
                    changedColumns: nil
                ))
            }
            count += 1
        }
        for n in notifications { await notify(n) }
        return count
    }
}
