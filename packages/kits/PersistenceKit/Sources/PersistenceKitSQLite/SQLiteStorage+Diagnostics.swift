// SQLiteStorage+Diagnostics.swift
//
// SQLiteStorage's inventory snapshot and test seams over the backend.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteStorage {
    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await backend.captureInventorySnapshot(limits: limits)
    }

    /// Test seam: checkpoints run by closed bulk-write brackets.
    func bulkWriteCheckpointCount() async -> Int {
        await backend.bulkWriteCheckpointCount
    }

    /// Test seam: the connection's live `wal_autocheckpoint` threshold in pages.
    func walAutocheckpointPages() async throws -> Int64 {
        try await backend.pragmaInt64("wal_autocheckpoint")
    }

    /// Test seam: report how long each finished `transaction` waited for the
    /// connection and how long it held it. Reaches tests through
    /// `@testable import`; production never installs an observer.
    func setTransactionObserver(_ observer: (@Sendable (_ waited: Duration, _ held: Duration) -> Void)?) async {
        await backend.setTransactionObserver(observer)
    }

    func setSkipSummarySink(_ sink: LenientScanSkipSink?) async {
        await backend.setSkipSummarySink(sink)
    }

    /// Test seam: transaction openers parked on the gate, not plain writes.
    /// Tests poll queue state instead of sleeping; production never reads it.
    func gateWaiterCount() async -> Int {
        await backend.gateWaiterCount()
    }

    /// Test seam: plain writes and bulk-write closes parked behind a transaction, not transaction openers.
    func waitingWriteCount() async -> Int {
        await backend.waitingWriteCount()
    }
}
