// DrawerStore+markRecallTracesUsed.swift
//
// `markRecallTracesUsed`: Bulk-mark trace rows for a drawer target within a time window.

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
    /// Bulk-mark trace rows for a drawer target within a time window.
    ///
    /// Sets bit 0 (`flagUsed`) on every `recall_trace` row where
    /// `target == target` AND `recalledAt ∈ [since, now]` AND bit 0 is
    /// currently unset. This is the production reward-wiring path: ARIA
    /// decides "drawer D was used" and calls this once; the substrate
    /// flips whatever live trace rows exist for that drawer. Idempotent —
    /// rows already marked are skipped by the `bit0 = 0` predicate.
    ///
    /// The reward sweep keys by `target` (not trace-row id), so a single
    /// bulk UPDATE per target drawer is the correct granularity. The
    /// existing `markRecallTraceUsed(id:now:)` remains as the tested
    /// per-row primitive; this method is the ARIA path.
    ///
    /// - Parameters:
    ///   - target: the drawer id whose live trace rows to mark.
    ///   - since: lower bound (inclusive) of the time window.
    ///   - now:   upper bound (inclusive) of the time window; the
    ///            deterministic clock value the caller supplies.
    /// - Returns: number of rows whose bit was flipped (0 when all already
    ///            marked or no matching rows exist).
    public func markRecallTracesUsed(target: String, since: Date, now: Date) async throws -> Int {
        // Fetch matching trace rows in-memory and mark each one that is
        // not yet marked. PersistenceKit's row-store exposes a predicate
        // query + update surface, not arbitrary SQL; the fetch-then-update
        // pattern is consistent with markRecallTraceUsed(id:now:) and keeps
        // the query layer the single abstraction consumers of PersistenceKit
        // use. The window is bounded [since, now] so this is O(trace window)
        // not O(estate), and the trace table is bounded by retention pruning.
        let rows = try await storage.rowStore.query(
            table: "recall_trace",
            where: .and([
                .eq(Column(table: "recall_trace", name: "target"), .text(target)),
                .gte(
                    Column(table: "recall_trace", name: "recalledAt"),
                    .timestamp(since)
                ),
                .lte(
                    Column(table: "recall_trace", name: "recalledAt"),
                    .timestamp(now)
                ),
            ])
        )
        let items = try rows.map(Self.recallTraceFromRow)
        var touched = 0
        for item in items where !item.used {
            let updated = RecallTraceItem(
                id: item.id,
                target: item.target,
                recalledAt: item.recalledAt,
                score: item.score,
                operationalBitmap: item.operationalBitmap | RecallTraceItem.flagUsed,
                door: item.door,
                composition: item.composition,
                laneRanks: item.laneRanks
            )
            try await storage.rowStore.update(
                table: "recall_trace",
                values: Self.recallTraceValues(updated),
                where: .eq(Column(table: "recall_trace", name: "id"), .text(item.id))
            )
            touched += 1
        }
        return touched
    }
}
