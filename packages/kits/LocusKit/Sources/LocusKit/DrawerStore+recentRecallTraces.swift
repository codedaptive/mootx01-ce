// DrawerStore+recentRecallTraces.swift
//
// `recentRecallTraces`: Trace rows whose `recalledAt` falls in `[since, now]` (inclusive), ordered
// ascending (oldest first).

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
    /// Trace rows whose `recalledAt` falls in `[since, now]` (inclusive),
    /// ordered ascending (oldest first). This is the two-sided reward window
    /// the dreaming daemon uses: `since` is `now - tickInterval`; `now` is the
    /// deterministic clock the caller supplies. Rows outside the upper bound
    /// are excluded so future rows are never pulled into a past cycle.
    public func recentRecallTraces(since: Date, now: Date) async throws -> [RecallTraceItem] {
        let rows = try await storage.rowStore.query(
            table: "recall_trace",
            where: .and([
                .gte(
                    Column(table: "recall_trace", name: "recalledAt"),
                    .timestamp(since)
                ),
                .lte(
                    Column(table: "recall_trace", name: "recalledAt"),
                    .timestamp(now)
                ),
            ]),
            orderBy: [OrderClause(
                column: Column(table: "recall_trace", name: "recalledAt"),
                direction: .ascending)],
            limit: nil,
            offset: nil
        )
        return try rows.map(Self.recallTraceFromRow)
    }
}
