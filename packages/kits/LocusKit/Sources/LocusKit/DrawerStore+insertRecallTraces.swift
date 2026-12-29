// DrawerStore+insertRecallTraces.swift
//
// `insertRecallTraces`: Batch-insert a set of recall trace rows in a single transaction.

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
    /// Batch-insert a set of recall trace rows in a single transaction.
    ///
    /// This is the performance-correct path for recall tracing: tracing every
    /// drawer in the filtered set with one INSERT per drawer is O(N) in the
    /// estate size and the dominant cost at scale (~135ms for 1,040 inserts on
    /// a 1,040-drawer estate). A batched insert amortises the transaction
    /// overhead across all rows, reducing the commit count from N to 1.
    ///
    /// Callers must supply only the bounded candidate set that was actually
    /// returned to the caller (the drained frontierK rows), not the full
    /// filtered set. The reward sweep only needs rows the caller received.
    ///
    /// Empty `items` is a no-op (no transaction opened, no storage touched).
    /// Conflicting ids in the batch surface as duplicateKey from the primary-key
    /// constraint; the transaction rolls back the entire batch on the first
    /// conflict, consistent with the single-insert contract.
    ///
    /// The caller's `now` stamps the source transaction's derived rows.
    public func insertRecallTraces(_ items: [RecallTraceItem], now: Date) async throws {
        guard !items.isEmpty else { return }
        try await sourceTransaction(isolation: .serializable, now: now) { txn in
            for item in items {
                _ = try await txn.rowStore.insert(
                    table: "recall_trace",
                    values: Self.recallTraceValues(item))
            }
        }
    }
}
