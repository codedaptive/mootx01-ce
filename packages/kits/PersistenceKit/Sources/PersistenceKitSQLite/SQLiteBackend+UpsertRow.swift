// SQLiteBackend+UpsertRow.swift
//
// The backend's upsertRow.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    // The at-rest encryption seam (ENC-01) runs on every write verb —
    // insertRow, upsertRow and updateRows — so no verb can place plaintext in
    // a protected column on an encrypting estate. upsertRow was the last one
    // wired: the earlier design assumed upsert only ever reached non-content
    // tables (manifest, container_fingerprints, node_bundles), but snapshot
    // replication upserts drawer rows it has just read back as plaintext, so
    // upsert is a content write path in practice. Sealing here rather than in
    // the replication layer keeps the destination's key inside the store that
    // owns it.
    func upsertRow(table: String, values: [String: TypedValue], conflictColumns: [String], origin: ChangeOrigin = .local) throws -> RowHandle {
        // SQL-identifier injection guard: validate
        // the table name, all value-map column names, and the conflict-column list
        // before interpolating into the INSERT … ON CONFLICT … DO UPDATE SQL.
        // Shares the `validateSQLIdentifier` seam in PersistenceKit core with every
        // other backend, so there is no forked validator.
        try validateSQLIdentifier(table)
        for name in values.keys { try validateSQLIdentifier(name) }
        for name in conflictColumns { try validateSQLIdentifier(name) }
        // At-rest encryption seam (mode 2/3): seal this table's protected
        // columns and stamp the key identifier before binding, matching
        // insertRow and updateRows. No-op for mode 1 and for tables with no
        // protected columns. Sealing cannot disturb the ON CONFLICT match:
        // each protected table's conflict column is its primary key ("id" on
        // "drawers", "key" on "estate_preferences"), which is never protected.
        let values = try encryptedForWrite(values, table: table, config: encryptionConfig)
        // Structural safety net beneath the seam: after sealing, protected
        // text can only remain if the seam could not run.
        try assertContentKeyIDInvariant(values, table: table, config: encryptionConfig)
        let sortedKeys = values.keys.sorted()
        let cols = sortedKeys.map { "\"\($0)\"" }.joined(separator: ", ")
        let placeholders = Array(repeating: "?", count: sortedKeys.count).joined(separator: ", ")
        let conflictCols = conflictColumns.map { "\"\($0)\"" }.joined(separator: ", ")
        let updateCols = sortedKeys
            .filter { !conflictColumns.contains($0) }
            .map { "\"\($0)\" = excluded.\"\($0)\"" }
            .joined(separator: ", ")
        var sql = "INSERT INTO \(SQLQuoting.identifier(table)) (\(cols)) VALUES (\(placeholders))"
        if !conflictColumns.isEmpty {
            sql += " ON CONFLICT(\(conflictCols))"
            sql += updateCols.isEmpty ? " DO NOTHING" : " DO UPDATE SET \(updateCols)"
        }
        // prepareCached: SQL for a given (table, shape) is identical across a
        // bulk loop — parse once, replay from the connection's statement cache
        // (best-practices §5; the per-row re-parse was a measured 50k-import
        // hot spot). finalize() on a cached statement resets it for reuse.
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        for (i, key) in sortedKeys.enumerated() {
            try stmt.bind(values[key]!, at: Int32(i + 1))
        }
        // Pre-read existing row before the upsert for changedColumns diff (CVK-WB4).
        // One O(1) SELECT on the conflict-column index before the INSERT ON CONFLICT.
        // The SQLite actor serializes writes so there is no interleaving between
        // this read and the upsert below. If the row exists, compute the column diff;
        // if not, treat as insert (all columns are new).
        //
        // On an encrypting estate this diff OVER-REPORTS protected columns, by
        // design. fetchRowByConflictColumns is a raw SELECT that does not run
        // decryptedForRead, so it returns stored ciphertext, and the seam above
        // re-seals under a fresh AES-GCM nonce every call. Identical plaintext
        // therefore compares unequal and the column is reported changed. That
        // is conservative in the safe direction: changedColumns drives
        // ConvergenceKit's field-level LWW column stamping, where an extra
        // stamp is redundant work and a missing one would lose an update.
        // Decrypting the pre-read to compare plaintext would add a decrypt per
        // row on the replication hot path to save that redundancy — not worth
        // it. This is a known trade, not an oversight.
        // This read also supplies a keyless upsert's fallback row_id. A read
        // or decode failure must fail the write, not masquerade as an insert.
        let existingRowForDiff = try fetchRowByConflictColumns(
            table: table, values: values, conflictColumns: conflictColumns)
        try failIfTransactionEndedByStatement()
        _ = try stmt.step()
        let changes = sqlite3_changes(connection.handle)
        let changeKey: RowKey?
        if tableDeclarations[table]?.table.primaryKey.isEmpty ?? true,
           decodedRowID(values["row_id"]) == nil,
           let existing = existingRowForDiff {
            // An omitted or undecodable written row_id uses the stored value
            // BEFORE the upsert, even when this write replaces it (B-11).
            changeKey = decodedRowID(existing["row_id"])
        } else {
            changeKey = extractRowKey(table: table, values: values)
        }
        // S-76: an unkeyed upsert hit returns a fresh handle but emits no change.
        let key = changeKey ?? UUID()
        let changedCols: Set<String>
        if let existing = existingRowForDiff {
            // Upsert-as-update: stamp only columns that differ from the stored row.
            changedCols = Set(values.keys.filter { existing[$0] != values[$0] })
        } else {
            // Upsert-as-insert: all written columns are "new".
            changedCols = Set(values.keys)
        }
        // Statement outcome distinguishes DO NOTHING from DO UPDATE with an
        // empty diff: identical-value updates still announce one change.
        if changes > 0, let changeKey {
            notifyObservers(TableChange(
                table: table, event: .update, rowKey: changeKey, values: values, origin: origin,
                changedColumns: changedCols
            ))
        }
        return RowHandle(table: table, key: key)
    }
}
