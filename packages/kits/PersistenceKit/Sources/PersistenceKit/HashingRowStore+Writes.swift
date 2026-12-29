// HashingRowStore+Writes.swift
//
// HashingRowStore write interception: insert, upsert and update hash the
// row before the backing write and emit its dirty-chain event after it.

import Foundation

extension HashingRowStore {
    // MARK: - Write interception
    //
    // Hash computation is synchronous with the write: the hash is computed
    // BEFORE the row is committed, then merged into the values dict as a
    // `content_hash` column. The backing store receives the augmented values
    // in a single write — no window between row commit and hash storage.

    public func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        let augmented = augmentWithHash(table: table, values: values)
        let handle = try await backing.insert(table: table, values: augmented.values)
        if let hashResult = augmented.hashResult {
            await emitDirtyChain(table: table, rowKey: handle.key, hashResult: hashResult)
        }
        return handle
    }

    @discardableResult
    public func upsert(
        table: String,
        values: [String: TypedValue],
        conflictColumns: [String]
    ) async throws -> RowHandle {
        // For hashable tables, detect whether this upsert will hit an existing
        // row (update path) or insert a new row. If it's an update, hash the
        // full committed row (current columns merged with incoming values) rather
        // than just the incoming values dict, which omits unchanged columns
        //.
        //
        // The conflict column is typically "id" (UUID primary key). We build a
        // point-lookup predicate from the first conflict column value to find
        // the existing row; if found, merge and hash from the merged state.
        if config.hashableTables.contains(table),
           let firstConflictCol = conflictColumns.first,
           let conflictValue = values[firstConflictCol],
           case .uuid(let rowKey) = conflictValue {
            let eqPred = StoragePredicate.eq(Column(table: table, name: firstConflictCol), conflictValue)
            let existing = try await backing.query(
                table: table, where: eqPred, orderBy: [], limit: 1, offset: nil)
            if let currentRow = existing.first {
                // Upsert resolves to an update: merge incoming values over current row.
                var merged = currentRow.values
                for (k, v) in values { merged[k] = v }
                let augmented = augmentWithHashForKnownKey(table: table, rowKey: rowKey, mergedValues: merged)
                let handle = try await backing.upsert(
                    table: table, values: augmented.values, conflictColumns: conflictColumns)
                if let hashResult = augmented.hashResult {
                    await emitDirtyChain(table: table, rowKey: handle.key, hashResult: hashResult)
                }
                return handle
            }
        }
        // Insert path (no existing row) or non-hashable table: incoming values
        // IS the full row, so the existing augment logic is correct.
        let augmented = augmentWithHash(table: table, values: values)
        let handle = try await backing.upsert(
            table: table, values: augmented.values, conflictColumns: conflictColumns)
        if let hashResult = augmented.hashResult {
            await emitDirtyChain(table: table, rowKey: handle.key, hashResult: hashResult)
        }
        return handle
    }

    @discardableResult
    public func update(
        table: String,
        values: [String: TypedValue],
        where predicate: StoragePredicate
    ) async throws -> Int {
        // For hashable tables with a single-row UUID predicate, hash the full
        // committed row (current columns merged with the SET values) rather than
        // just the partial SET-column dict. Without pre-reading,
        // the hash omits all unchanged columns, producing a hash for a partial
        // row that diverges from the actual committed row state.
        //
        // Batch updates (no single-row UUID predicate) still use the existing
        // augment path: the consuming kit is responsible for re-hashing affected
        // rows (consistent with CachingRowStore's batch-invalidation model).
        if config.hashableTables.contains(table),
           let rowKey = extractSingleRowKey(from: predicate) {
            let existing = try await backing.query(
                table: table, where: predicate, orderBy: [], limit: 1, offset: nil)
            if let currentRow = existing.first {
                var merged = currentRow.values
                for (k, v) in values { merged[k] = v }
                let augmented = augmentWithHashForKnownKey(table: table, rowKey: rowKey, mergedValues: merged)
                let count = try await backing.update(
                    table: table, values: augmented.values, where: predicate)
                if count > 0, let hashResult = augmented.hashResult {
                    await emitDirtyChain(table: table, rowKey: rowKey, hashResult: hashResult)
                }
                return count
            }
        }
        // Non-hashable table or batch update (no single UUID key).
        let augmented = augmentWithHash(table: table, values: values)
        let count = try await backing.update(
            table: table, values: augmented.values, where: predicate)
        // For single-row updates via UUID predicate, extract key and emit.
        // Batch updates skip the dirty-chain event — the consuming kit is
        // responsible for re-hashing affected rows (consistent with
        // CachingRowStore's invalidation model for batch updates).
        if count > 0, let hashResult = augmented.hashResult,
           let rowKey = extractSingleRowKey(from: predicate) {
            await emitDirtyChain(table: table, rowKey: rowKey, hashResult: hashResult)
        }
        return count
    }
}
