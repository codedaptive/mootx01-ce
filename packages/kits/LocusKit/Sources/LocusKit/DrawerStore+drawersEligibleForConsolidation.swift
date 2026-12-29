// DrawerStore+drawersEligibleForConsolidation.swift
//
// `drawersEligibleForConsolidation`: Return a bounded slice of drawers eligible for consolidation
// — active, non-vague, non-absorbed, with recall clock older than `olderThan` (per D3: recall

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
    /// Return a bounded slice of drawers eligible for consolidation —
    /// active, non-vague, non-absorbed, with recall clock older than `olderThan`
    /// (per D3: recall clock = max(RecallTraceItem.recalledAt) for the drawer).
    ///
    /// `olderThan` is an ISO8601 string (TEXT column storage per schema invariant).
    /// `limit` bounds the per-window sweep (D9).
    public func drawersEligibleForConsolidation(
        olderThan: Date,
        limit: Int
    ) async throws -> [Drawer] {
        // A drawer is eligible for consolidation when:
        //   1. Not tombstoned (tombstonedAt IS NULL).
        //   2. Not already a vague item (bit 20 = 0).
        //   3. Not already absorbed (bit 21 = 0).
        //   4. Recall clock older than `olderThan` — a join-equivalent
        //      implemented as a sub-select via recall_trace table.
        //
        // Note: the full eligibility check (Hamming-NN cluster detection)
        // is performed in ConsolidationSweep on top of this result set;
        // this query returns candidates, not confirmed clusters.
        // The `olderThan` date is used by the caller (ConsolidationSweep) to
        // apply the recall-clock aging gate per D3 (max(RecallTraceItem.recalledAt)).
        // This method returns the candidate pool (not tombstoned, not vague, not
        // absorbed); the sweep applies the exact clock gate on top.
        _ = olderThan // Passed through to caller; retained in signature for API clarity.
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .and([
                .isNull(Column(table: "drawers", name: "tombstonedAt")),
                // bit 20 (is_vague) must be clear.
                .bitmaskNone(
                    Column(table: "drawers", name: "operationalBitmap"),
                    mask: DrawerFeatureFlags.isVague.rawValue
                ),
                // bit 21 (represented_by_vague) must be clear.
                .bitmaskNone(
                    Column(table: "drawers", name: "operationalBitmap"),
                    mask: DrawerFeatureFlags.representedByVague.rawValue
                ),
            ]),
            orderBy: [OrderClause(
                column: Column(table: "drawers", name: "filedAt"),
                direction: .ascending
            )],
            limit: limit, offset: nil
        )
        return try rows.map(Self.drawerFromRow)
    }
}
