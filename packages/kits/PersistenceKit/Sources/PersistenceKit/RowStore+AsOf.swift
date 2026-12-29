// RowStore+AsOf.swift
//
// Protocol defaults of the RowStore as-of temporal queries.

import Foundation
import SubstrateTypes

public extension RowStore {
    // MARK: - As-of temporal query

    /// Temporal query: returns rows visible at the given `AsOfCoordinate`.
    ///
    /// - `.present` or `nil`: delegates to the standard `query(...)` — the
    ///   current live state.
    /// - `.asOf(hlc)`: returns rows whose HLC validity range includes the
    ///   given HLC. **Currently gated off** — returns
    ///   `StorageError.featureGated` until lineage-wide expunge
    ///   and the erasure overlay are both implemented.
    ///
    /// The filter logic (when ungated): a row with `created_hlc` and optional
    /// `tombstoned_hlc` is visible at HLC T when
    /// `created_hlc <= T AND (tombstoned_hlc IS NULL OR tombstoned_hlc > T)`.
    ///
    /// Default implementation handles the gate. Backends override once the
    /// gate is lifted to push the temporal filter into the engine.
    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        asOf: AsOfCoordinate?
    ) async throws -> [StorageRow] {
        switch asOf {
        case nil, .present:
            return try await query(
                table: table, where: predicate,
                orderBy: orderBy, limit: limit, offset: offset)
        case .asOf:
            throw StorageError.featureGated(feature: "asOfQuery")
        }
    }

    /// Temporal projected query: as-of variant of the column-projecting
    /// query. Same gating behavior as `query(..., asOf:)`.
    func query(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?,
        asOf: AsOfCoordinate?
    ) async throws -> [StorageRow] {
        switch asOf {
        case nil, .present:
            return try await query(
                table: table, where: predicate,
                orderBy: orderBy, limit: limit, offset: offset,
                columns: columns)
        case .asOf:
            throw StorageError.featureGated(feature: "asOfQuery")
        }
    }

    /// Temporal skip-corrupt query: as-of variant of `querySkipCorrupt`.
    /// Same gating behavior as `query(..., asOf:)`.
    func querySkipCorrupt(
        table: String,
        where predicate: StoragePredicate?,
        orderBy: [OrderClause],
        limit: Int?,
        offset: Int?,
        columns: [String]?,
        asOf: AsOfCoordinate?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        switch asOf {
        case nil, .present:
            return try await querySkipCorrupt(
                table: table, where: predicate,
                orderBy: orderBy, limit: limit, offset: offset,
                columns: columns)
        case .asOf:
            throw StorageError.featureGated(feature: "asOfQuery")
        }
    }
}
