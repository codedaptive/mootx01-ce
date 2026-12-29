// RowStore+InList.swift
//
// Chunked `IN (...)` reads, updates and deletes on a RowStore, one
// statement per `InList.chunkSize` values (InList.swift says why).

import Foundation

public extension RowStore {
    /// Read every row whose `column` is one of `values` (and that satisfies
    /// `extra`), one statement per chunk of `InList.chunkSize`. Rows come
    /// back chunk by chunk; the order across chunks is unspecified, so a
    /// caller that needs an order sorts the merged rows itself.
    ///
    /// `values` must be distinct: a value present in two chunks would return
    /// its row twice. An empty `values` returns no rows without touching the
    /// store.
    func queryIn(
        table: String, column: Column, values: [TypedValue],
        extra: StoragePredicate? = nil, columns: [String]? = nil
    ) async throws -> [StorageRow] {
        var rows: [StorageRow] = []
        for chunk in InList.chunks(values) {
            let predicate = InList.predicate(column: column, chunk: chunk, extra: extra)
            rows += try await query(
                table: table, where: predicate, orderBy: [], limit: nil, offset: nil,
                columns: columns)
        }
        return rows
    }

    /// Update every row whose `column` is one of `values` (and that
    /// satisfies `extra`), one statement per chunk; returns the total rows
    /// updated. `values` must be distinct, as for `queryIn`.
    @discardableResult
    func updateIn(
        table: String, set: [String: TypedValue], column: Column, values: [TypedValue],
        extra: StoragePredicate? = nil
    ) async throws -> Int {
        var updated = 0
        for chunk in InList.chunks(values) {
            updated += try await update(
                table: table, values: set,
                where: InList.predicate(column: column, chunk: chunk, extra: extra))
        }
        return updated
    }

    /// Delete every row whose `column` is one of `values` (and that
    /// satisfies `extra`), one statement per chunk; returns the total rows
    /// deleted. `values` must be distinct, as for `queryIn`.
    @discardableResult
    func deleteIn(
        table: String, column: Column, values: [TypedValue], extra: StoragePredicate? = nil
    ) async throws -> Int {
        var deleted = 0
        for chunk in InList.chunks(values) {
            deleted += try await delete(
                table: table, where: InList.predicate(column: column, chunk: chunk, extra: extra))
        }
        return deleted
    }
}
