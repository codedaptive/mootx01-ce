// DrawerStore+ActiveDrawersAfter.swift
//
// Keyset pages of active drawers after an id.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Bounded page of active (non-tombstoned) drawers, ordered by `id`
    /// ascending, optionally starting strictly after `afterID`. `.full`
    /// hydration (content included) — matches `allDrawers()`'s contract.
    ///
    /// Built for GeniusLocusKit's `reindexMissing` backfill (see
    /// EncodeIntake.swift). That loop runs up to 1000 passes and needs only
    /// the drawers not yet present in the Corpus BundleStore. Calling
    /// `allDrawers()` on each pass would be an unbounded, full-table scan per
    /// pass, so this method lets the caller walk the `drawers` table once
    /// across the whole run, in bounded `limit`-sized pages, advancing
    /// `afterID` forward each pass — O(N_estate) total across the run instead
    /// of O(passes × N_estate).
    ///
    /// Ordered by `id` (not `filedAt`) because the caller has no ordering
    /// requirement here, only a "visit every row exactly once" requirement;
    /// `id` is the declared TEXT primary key, present on every backend
    /// (SQLite, PostgreSQL, InMemory), so a simple `id > afterID` cursor is
    /// portable (on PostgreSQL the page is served by the byte-order index
    /// `idx_drawers_active_id_bytes`, not the primary key's) and does not
    /// need the `(eventTime, content, id)` compound key `allDrawers(hydrationLevel:limit:direction:)` uses for its
    /// recall-facing recency ordering.
    ///
    /// - Parameters:
    ///   - afterID: exclusive lower bound on `id`; `nil` starts from the
    ///     beginning of the table.
    ///   - limit: maximum rows to return; `LIMIT` is applied at the
    ///     storage tier, so this is O(min(N_estate, limit)) per call.
    public func activeDrawersAfter(id afterID: String?, limit: Int) async throws -> [Drawer] {
        let idColumn = Column(table: "drawers", name: "id")
        let tombstoneClause = StoragePredicate.isNull(Column(table: "drawers", name: "tombstonedAt"))
        let predicate: StoragePredicate = afterID.map {
            .and([tombstoneClause, .gt(idColumn, .text($0))])
        } ?? tombstoneClause
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: predicate,
            orderBy: [OrderClause(column: idColumn, direction: .ascending)],
            limit: limit,
            offset: nil
        )
        return try decodeDrawerRowsResilient(rows, scan: "activeDrawersAfter(id:limit:)")
    }
}
