// DrawerStore+MarkRecallTraceUsed.swift
//
// `markRecallTraceUsed`: mark one recall trace used.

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
    /// Mark a trace row's `used` flag (bit 0 of operationalBitmap).
    /// The reward path calls this when it has processed the row.
    /// Performs a sequential read-modify-write: fetches the current row,
    /// ORs bit 0 into the operationalBitmap, then writes it back. There
    /// is no wrapping transaction — the fetch and update are separate
    /// storage calls. A no-op if the row is already marked used.
    ///
    /// - Parameters:
    ///   - id: the RecallTraceItem id to mark
    ///   - now: deterministic clock value per the fleet rule
    /// - Throws: LocusKitError.notFound if `id` is absent.
    public func markRecallTraceUsed(id: String, now: Date) async throws {
        // Fetch the current row inside the caller's concurrency
        // context. If absent, surface a clear error rather than
        // silently succeeding (which would mask a stale reward signal).
        guard let item = try await getRecallTrace(id: id) else {
            throw LocusKitError.recallTraceItemNotFound(id: id)
        }
        guard !item.used else {
            // Already marked — idempotent path. No write needed.
            return
        }
        let newBitmap = item.operationalBitmap | RecallTraceItem.flagUsed
        let updated = RecallTraceItem(
            id: item.id,
            target: item.target,
            recalledAt: item.recalledAt,
            score: item.score,
            operationalBitmap: newBitmap,
            door: item.door,
            composition: item.composition,
            laneRanks: item.laneRanks)
        try await storage.rowStore.update(
            table: "recall_trace",
            values: Self.recallTraceValues(updated),
            where: .eq(Column(table: "recall_trace", name: "id"), .text(id)))
    }
}
