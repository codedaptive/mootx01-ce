// InMemoryStateActor+RowInsert.swift
//
// Row insert and upsert (called by InMemoryRowStore), with the upsert's
// conflict lookup.

import Foundation
import PersistenceKit
import SubstrateTypes

extension InMemoryStateActor {
    func insertRow(
        table: String,
        values: [String: TypedValue],
        origin: ChangeOrigin = .local
    ) async throws -> RowHandle {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        // Rows are written through `state.tables[table]?.` so the table is
        // mutated in place. A local copy written back would hold a second
        // reference to the rows dictionary, and the write would copy the whole
        // dictionary on every call. Only the declaration (small) is read out.
        guard let declaration = state.tables[table]?.declaration else {
            throw StorageError.invalidQuery(detail: "insert: table \(table) not found")
        }
        let identity = resolveOrAllocateKey(declaration: declaration, values: values)
        if state.tables[table]?.rows[identity] != nil {
            throw StorageError.duplicateKey(table: table, key: identity.rowKey.uuidString)
        }
        let key = changeKey(declaration: declaration, values: values, identity: identity) ?? identity.rowKey
        let stored = Self.materializeGenerated(declaration, values)
        state.tables[table]?.store(stored, at: identity)
        // changedColumns for insert = all stored column names (every column in the
        // row is "new"). Passed through to ConvergenceKit for precision LWW stamping.
        await notify(TableChange(
            table: table, event: .insert, rowKey: key, values: stored, origin: origin,
            changedColumns: Set(stored.keys)
        ))
        return RowHandle(table: table, key: key)
    }

    func upsertRow(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String],
        origin: ChangeOrigin = .local
    ) async throws -> RowHandle {
        let counted = await admitWrite()
        defer { if counted { writeFinished() } }
        // In-place table writes, as in `insertRow`.
        guard let declaration = state.tables[table]?.declaration else {
            throw StorageError.invalidQuery(detail: "upsert: table \(table) not found")
        }
        let existing = conflictingRow(table: table, values: values, conflictColumns: conflictColumns)
        if let (existingKey, existingRow) = existing {
            // A keyless hit first decodes the written row_id, then the stored
            // row_id BEFORE the write, even if the write replaces it with junk.
            let announcedKey = changeKey(declaration: declaration, values: values, identity: existingKey)
                ?? (declaration.primaryKey.isEmpty
                    ? changeKey(declaration: declaration, values: existingRow, identity: existingKey) : nil)
            // With neither row_id decodable, S-76 requires a fresh handle key
            // but no change; the slot key must not escape through this handle.
            let key = announcedKey ?? UUID()
            // Match ON CONFLICT DO NOTHING by statement shape, not value equality.
            // Writing any non-conflict column still records an update, even if equal.
            if values.keys.allSatisfy({ conflictColumns.contains($0) }) {
                return RowHandle(table: table, key: key)
            }
            var merged = existingRow
            for (k, v) in values { merged[k] = v }
            merged = Self.materializeGenerated(declaration, merged)
            // `store` moves the index entries from the old row to the merged
            // one: the write can rewrite an indexed column.
            state.tables[table]?.store(merged, at: existingKey)
            // changedColumns for upsert-as-update = columns whose value differs
            // between the pre-upsert row and the merged result.
            let changed = Set(merged.keys.filter { existingRow[$0] != merged[$0] })
            if let announcedKey {
                await notify(TableChange(
                    table: table, event: .update, rowKey: announcedKey, values: merged,
                    origin: origin, changedColumns: changed
                ))
            }
            return RowHandle(table: table, key: key)
        }
        let identity = resolveOrAllocateKey(declaration: declaration, values: values)
        let key = changeKey(declaration: declaration, values: values, identity: identity) ?? identity.rowKey
        let stored = Self.materializeGenerated(declaration, values)
        // A row already held at this identity (no conflict-column match, but the
        // same primary-key identity) is displaced; `store` drops its index entries.
        state.tables[table]?.store(stored, at: identity)
        // changedColumns for upsert-as-insert = all stored column names (new row).
        await notify(TableChange(
            table: table, event: .insert, rowKey: key, values: stored, origin: origin,
            changedColumns: Set(stored.keys)
        ))
        return RowHandle(table: table, key: key)
    }

    /// The row an upsert of `values` conflicts with, or nil for none: every
    /// `conflictColumns` value must be present on both sides and compare equal
    /// under `TypedValueComparator`: text by bytes, and a `.uuid` equal to its
    /// uppercase text. This stored-value comparison keeps int and float separate
    /// and NULL equal to NULL; it is not the predicate-only numeric policy or
    /// SQLite ON CONFLICT semantics. Empty `conflictColumns` conflicts with any row.
    ///
    /// Among several conflicting rows the one returned is the first in the
    /// order a scan of the table's rows meets them, on both paths: the scan
    /// stops at it, and the indexed path picks it from its candidates.
    ///
    /// When the table's index answers the lookup
    /// (`InMemoryKeyIndex.conflictCandidates`), only its candidates are
    /// checked; otherwise every row is, until a hit. `rowsEvaluated` counts
    /// each row checked. The table is read inside this function, so no copy of
    /// it outlives the call.
    private func conflictingRow(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) -> (key: InMemoryRowIdentity, value: [String: TypedValue])? {
        guard let t = state.tables[table] else { return nil }
        func conflicts(_ row: [String: TypedValue]) -> Bool {
            conflictColumns.allSatisfy { col in
                if let lhs = row[col], let rhs = values[col] { return TypedValueComparator.compare(lhs, rhs) == 0 }
                return false
            }
        }
        if let candidates = t.keyIndex.conflictCandidates(conflictColumns: conflictColumns, values: values) {
            // The candidates are a Set, whose order is not the rows' order, so
            // the first conflicting candidate met is not necessarily the scan's
            // hit. A Dictionary iterates in ascending `Index` order, so the
            // scan's hit is the conflicting candidate at the lowest index into
            // `t.rows`: one hash lookup per candidate, never a walk of the
            // table. A candidate after the best hit so far cannot win and is
            // not checked.
            var hit: Dictionary<InMemoryRowIdentity, [String: TypedValue]>.Index?
            for k in candidates {
                guard let index = t.rows.index(forKey: k) else { continue }
                if let best = hit, best < index { continue }
                rowsEvaluated += 1
                if conflicts(t.rows[index].value) { hit = index }
            }
            return hit.map { t.rows[$0] }
        }
        for (k, row) in t.rows {
            rowsEvaluated += 1
            if conflicts(row) { return (k, row) }
        }
        return nil
    }
}
