// DrawerStore+recallTraceSince.swift
//
// `recallTraceSince`: Fetch all trace rows whose recalledAt is at or after `since`, ordered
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
    /// Fetch all trace rows whose recalledAt is at or after `since`,
    /// ordered ascending (oldest first). Used by the reward sweep.
    public func recallTraceSince(_ since: Date) async throws -> [RecallTraceItem] {
        let rows = try await storage.rowStore.query(
            table: "recall_trace",
            where: .gte(
                Column(table: "recall_trace", name: "recalledAt"),
                .timestamp(since)
            ),
            orderBy: [OrderClause(
                column: Column(table: "recall_trace", name: "recalledAt"),
                direction: .ascending)],
            limit: nil,
            offset: nil
        )
        return try rows.map(Self.recallTraceFromRow)
    }
}
