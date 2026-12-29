// SQLiteBackend+UpdateRows.swift
//
// The backend's updateRows.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    func updateRows(table: String, values: [String: TypedValue], where predicate: StoragePredicate) throws -> Int {
        // SQL-identifier injection guard: validate
        // the table name and all column names from the caller-supplied `values`
        // map before they reach the UPDATE SET clause. Shares the
        // `validateSQLIdentifier` seam in PersistenceKit core with every other backend.
        try validateSQLIdentifier(table)
        for name in values.keys { try validateSQLIdentifier(name) }
        try validateTextPredicate(table: table, predicate: predicate)
        // At-rest encryption seam (mode 2): UPDATE is a protected-text write
        // path since ssc_facts joined the protected column set (an SSC-facts
        // write is an UPDATE carrying "ssc_facts" text, and a subjecting
        // write one carrying "subject" —
        // PERSISTENCEKIT_SPEC §5, row-crypto protected columns). The seam seals any non-empty
        // text in a column protected for this table and stamps keyID; it is a
        // no-op for the bitmap/timestamp updates that were this path's only
        // traffic before, and for the expunge scrub (empty text is exempt so
        // erasure stays a plaintext-empty marker).
        let values = try encryptedForWrite(values, table: table, config: encryptionConfig)
        // Structural content/keyID invariant (FUP-D): after the seam, a
        // protected-text update on an encrypting estate must carry a keyID.
        try assertContentKeyIDInvariant(values, table: table, config: encryptionConfig)
        // An update nobody observes (no subscription names the table with the
        // `update` event, and no all-tables subscription exists) runs one
        // `UPDATE ... RETURNING <key column>` (a plain `UPDATE` without a key
        // column) and keeps the returned keys; delivery, at commit inside a
        // transaction and at once otherwise, builds key-only changes for any
        // receiver registered by then. The check runs inside the write turn: a
        // subscription registered before this statement selects the full path.
        guard updateIsObserved(table: table) else {
            return try updateRowsUnobserved(table: table, values: values, where: predicate)
        }
        // The full path pre-reads full stored rows for the changedColumns diff
        // and agreement pairing with RETURNING. Keep raw key cells even when
        // they cannot name a change: SET may give them a post-update identity.
        // Both key sources use the delete rule, independently of the declared
        // value decoder. Pre-read/decode failures abort before mutation.
        // The actor serializes the pre-read and UPDATE. Cost per call:
        // - a declared primary key, or a declared `row_id`: one `SELECT *`;
        // - neither declared: one `pragma_table_info` probe for a physical
        //   non-generated `row_id`, then the `SELECT *` when the probe finds it;
        // - no key column: the probe only. No pre-read runs and no change is
        //   emitted; the UPDATE still runs and returns its row count.
        // - an update nobody observes (returned above, not this path): no
        //   pre-read and no generated-column probe; one statement, `UPDATE ...
        //   RETURNING <key column>`, or a plain `UPDATE` when the table has no
        //   key column. The key column comes from `mutationKeyColumn(for:)`:
        //   the same `pragma_table_info` probe, run only when neither a primary
        //   key nor `row_id` is declared.
        // A non-empty pre-read also probes physical generated columns and adds
        // `RETURNING *` to the UPDATE. The precision enables fieldLevelLWW
        // column stamping and mixed-column storm-kill in ConvergenceKit.
        // The pre-read is part of the write: propagate read and decode errors
        // before UPDATE can run without the corresponding change notifications.
        // If SQLite ended an open transaction, runWrite maps the thrown error
        // to transactionEnded (B-2c).
        let oldRows = try fetchMatchingRowValues(table: table, predicate: predicate)
        let schema = tableDeclarations[table]?.table
        let pkColumns = schema?.primaryKey ?? []
        let keyColumn = pkColumns.first ?? "row_id"
        // SQLite resolves identifier letters case-insensitively; SET spelling
        // must not hide a key rewrite or leave a written column in the pairing.
        let setNames = Set(values.keys.map(Self.foldColumnName))
        let rewritesKey = setNames.contains(Self.foldColumnName(keyColumn))
        // Generated cells can change without being named in SET, so discover
        // physical generated columns even when custom DDL is not declared.
        let generatedNames = oldRows.isEmpty ? [] : try physicalGeneratedColumnNames(table: table)
        let projection = (oldRows.first?.values.keys.sorted() ?? []).filter {
            !setNames.contains(Self.foldColumnName($0)) && !generatedNames.contains(Self.foldColumnName($0))
        }
        let sortedKeys = values.keys.sorted()
        let setClause = sortedKeys.map { "\"\($0)\" = ?" }.joined(separator: ", ")
        let compiled = try SQLitePredicateCompiler.compile(predicate)
        var sql = "UPDATE \(SQLQuoting.identifier(table)) SET \(setClause) WHERE \(compiled.sql)"
        if !oldRows.isEmpty { sql += " RETURNING *" }
        // prepareCached: SQL for a given (table, shape) is identical across a
        // bulk loop — parse once, replay from the connection's statement cache
        // (best-practices §5; the per-row re-parse was a measured 50k-import
        // hot spot). finalize() on a cached statement resets it for reuse.
        let stmt = try connection.prepareCached(sql)
        defer { stmt.finalize() }
        var idx: Int32 = 1
        for key in sortedKeys {
            try stmt.bind(values[key]!, at: idx); idx += 1
        }
        for v in compiled.bindings {
            try stmt.bind(v, at: idx); idx += 1
        }
        let returned = try collectUpdateRows(
            stmt: stmt, table: table, schema: schema, keyColumn: keyColumn,
            projection: projection, returningRows: !oldRows.isEmpty)
        let changes = Int(sqlite3_changes(connection.handle))
        for oldRow in oldRows {
            let agreement = returned.classes[projection.compactMap { oldRow.values[$0] }]
            // RETURNING order is unspecified. Agreement on unwritten,
            // non-generated cells pairs rows without relying on that order.
            // Missing, unequal or undecodable members fail safe to nil values;
            // they never suppress an otherwise identifiable pre-read change.
            let keyCell = rewritesKey ? (agreement?.keyCell ?? returned.firstKeyCell) : oldRow.keyCell
            guard let keyCell, let key = keyCell.rowKey(primaryKey: pkColumns) else { continue }
            let changedCols: Set<String> = Set(values.keys.filter { oldRow.values[$0] != values[$0] })
            notifyObservers(TableChange(
                table: table, event: .update, rowKey: key, values: agreement?.values,
                changedColumns: changedCols
            ))
        }
        return changes
    }
}
