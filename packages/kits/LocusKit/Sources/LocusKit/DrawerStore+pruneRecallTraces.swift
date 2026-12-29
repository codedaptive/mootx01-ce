// DrawerStore+pruneRecallTraces.swift
//
// `pruneRecallTraces`: Delete recall-trace rows whose `recalledAt` is strictly before `cutoff`.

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
    /// Delete recall-trace rows whose `recalledAt` is strictly before
    /// `cutoff`. Returns the number of rows deleted.
    ///
    /// Called by the dreaming daemon's reward sweep after it has processed
    /// the window so stale rows do not accumulate indefinitely. The cutoff
    /// is expressed as a `Date`; the comparison uses the TEXT ISO8601
    /// convention used by the other trace queries (`recentRecallTraces`, `recallTraceSince`; `.lt` on a lexicographic
    /// ISO8601 string is equivalent to a numeric less-than on the timestamps,
    /// provided all values are in UTC, which the fleet date-storage rule guarantees).
    ///
    /// - Parameter cutoff: rows with `recalledAt < cutoff` are deleted.
    /// - Returns: the number of rows deleted.
    public func pruneRecallTraces(olderThan cutoff: Date) async throws -> Int {
        try await storage.rowStore.delete(
            table: "recall_trace",
            where: .lt(
                Column(table: "recall_trace", name: "recalledAt"),
                .timestamp(cutoff)
            )
        )
    }
}
