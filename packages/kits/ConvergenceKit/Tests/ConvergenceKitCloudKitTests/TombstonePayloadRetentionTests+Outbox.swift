// TombstonePayloadRetentionTests+Outbox.swift
//
// The outbox side of the tombstone-apply payload retention purge
// (CloudKitStateActor+PurgeSupersededOutboxEntries.swift:16 and the parked-entry
// purge in CloudKitStateActor+ApplyLWWInboundDelete.swift:15):
//   2. tombstone purges parked outbox entry (lastWriterWinsByHLC)
//   2b. an inbound winner cancels the older pending outbox entry
//   4. non-matching rows in skew queue and outbox are untouched
// The suite, its storage and record helpers, and the skew-queue cases are in
// TombstonePayloadRetentionTests.swift.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit

extension TombstonePayloadRetentionTests {

    // MARK: - Helpers

    /// Manually add a parked outbox entry for (tableName, rowKey).
    func enqueueParkedOutbox(
        tableName: String = "items", rowKey: UUID, hlcTime: Int64,
        storage: any Storage
    ) async throws {
        let rawHLC = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 1)
        let entry = OutboxEntry(
            id: UUID(),
            tableName: tableName,
            rowKey: rowKey.uuidString,
            event: .update,
            valuesData: nil,
            // Full-width wire encoding (HLC.wireBytes), not the legacy packed layout.
            hlcWireBytes: Data(rawHLC.wireBytes),
            enqueuedAt: ISO8601DateFormatter().string(from: Date()),
            retryCount: 3,
            isParked: true
        )
        try await OutboxStore.append(entry: entry, to: storage)
        // Force is_parked = 1 via the park() API (append may not set isParked directly).
        try await OutboxStore.park(id: entry.id, from: storage)
    }

    func parkedOutboxCount(tableName: String = "items", rowKey: UUID, storage: any Storage) async throws -> Int {
        let rows = try await OutboxStore.parkedEntries(from: storage)
        return rows.filter { $0.tableName == tableName && $0.rowKey == rowKey.uuidString }.count
    }

    // MARK: - Case 2: tombstone purges parked outbox entry (lastWriterWinsByHLC)

    @Test("tombstone purges parked outbox entry (lastWriterWinsByHLC)")
    func tombstonePurgesParkedOutboxEntry() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()

        // Seed the row at T=500.
        try await engine.applyInbound(
            makeUpsert(id: rowID, note: "row", hlcTime: 500),
            syncedTable: lwwTable, storage: storage)

        // Enqueue a parked outbox entry for this row.
        try await enqueueParkedOutbox(rowKey: rowID, hlcTime: 600, storage: storage)
        let beforeParked = try await parkedOutboxCount(rowKey: rowID, storage: storage)
        #expect(beforeParked == 1, "parked outbox entry must exist before tombstone apply")

        // Apply tombstone at T=1000 — wins.
        try await engine.applyInbound(
            makeTombstone(id: rowID, hlcTime: 1000),
            syncedTable: lwwTable, storage: storage)

        // The parked outbox entry must be purged, so it is not retained indefinitely.
        let afterParked = try await parkedOutboxCount(rowKey: rowID, storage: storage)
        #expect(afterParked == 0,
                "parked outbox entry must be purged when tombstone applies (P5-M1b / P4-M4)")
    }

    // MARK: - Case 2b: an inbound winner cancels the older PENDING outbox entry

    /// Add a pending (not parked) outbox entry for (tableName, rowKey), as a
    /// local write the device has not pushed yet would leave behind.
    func enqueuePendingOutbox(
        tableName: String = "items", rowKey: UUID, hlcTime: Int64,
        storage: any Storage
    ) async throws {
        let rawHLC = HLC(physicalTime: hlcTime, logicalCount: 0, nodeID: 2)
        try await OutboxStore.append(entry: OutboxEntry(
            id: UUID(),
            tableName: tableName,
            rowKey: rowKey.uuidString,
            event: .update,
            valuesData: nil,
            hlcWireBytes: Data(rawHLC.wireBytes),
            enqueuedAt: ISO8601DateFormatter().string(from: Date()),
            retryCount: 0,
            isParked: false
        ), to: storage)
    }

    func pendingOutboxCount(tableName: String = "items", rowKey: UUID, storage: any Storage) async throws -> Int {
        let rows = try await OutboxStore.readBatch(from: storage)
        return rows.filter { $0.tableName == tableName && $0.rowKey == rowKey.uuidString }.count
    }

    @Test("an inbound tombstone cancels an older pending outbox entry and keeps a newer one")
    func inboundWinnerCancelsOlderPendingOutboxEntry() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)

        // Row 1: the device queued an edit at T=600, then a delete at T=1000
        // arrives. The delete won the clock; the queued edit must not be
        // pushed afterwards, or the cloud would take it and revive the row.
        let older = UUID()
        try await engine.applyInbound(makeUpsert(id: older, note: "row", hlcTime: 500),
                                      syncedTable: lwwTable, storage: storage)
        try await enqueuePendingOutbox(rowKey: older, hlcTime: 600, storage: storage)
        #expect(try await pendingOutboxCount(rowKey: older, storage: storage) == 1)
        try await engine.applyInbound(makeTombstone(id: older, hlcTime: 1000),
                                      syncedTable: lwwTable, storage: storage)
        #expect(try await pendingOutboxCount(rowKey: older, storage: storage) == 0,
                "a pending entry older than the tombstone that beat it is cancelled")

        // Row 2: the queued edit at T=1100 is newer than the delete at T=1000.
        // It won; it stays queued and will be pushed.
        let newer = UUID()
        try await engine.applyInbound(makeUpsert(id: newer, note: "row", hlcTime: 500),
                                      syncedTable: lwwTable, storage: storage)
        try await enqueuePendingOutbox(rowKey: newer, hlcTime: 1100, storage: storage)
        try await engine.applyInbound(makeTombstone(id: newer, hlcTime: 1000),
                                      syncedTable: lwwTable, storage: storage)
        #expect(try await pendingOutboxCount(rowKey: newer, storage: storage) == 1,
                "a pending entry newer than the tombstone is kept")
    }

    @Test("an inbound edit that wins cancels an older pending outbox entry (lastWriterWinsByHLC)")
    func inboundEditCancelsOlderPendingOutboxEntry() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let rowID = UUID()
        try await engine.applyInbound(makeUpsert(id: rowID, note: "v1", hlcTime: 500),
                                      syncedTable: lwwTable, storage: storage)
        try await enqueuePendingOutbox(rowKey: rowID, hlcTime: 600, storage: storage)
        try await engine.applyInbound(makeUpsert(id: rowID, note: "v2", hlcTime: 1000),
                                      syncedTable: lwwTable, storage: storage)
        #expect(try await pendingOutboxCount(rowKey: rowID, storage: storage) == 0,
                "the remote edit at T=1000 beat the queued edit at T=600; the queued edit is cancelled")
    }

    // MARK: - Case 4: non-matching rows are untouched

    @Test("tombstone purge does not affect entries for a different rowKey")
    func nonMatchingRowsUntouched() async throws {
        let storage = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let targetID = UUID()
        let otherID  = UUID()

        // Seed both rows.
        try await engine.applyInbound(
            makeUpsert(id: targetID, note: "target", hlcTime: 500),
            syncedTable: lwwTable, storage: storage)
        try await engine.applyInbound(
            makeUpsert(id: otherID, note: "other", hlcTime: 500),
            syncedTable: lwwTable, storage: storage)

        // Enqueue skew entry for OTHER row.
        try await enqueueSkewEntry(id: otherID, note: "other-skew", hlcTime: 800, storage: storage)
        // Enqueue parked outbox entry for OTHER row.
        try await enqueueParkedOutbox(rowKey: otherID, hlcTime: 600, storage: storage)

        // Apply tombstone only for TARGET row.
        try await engine.applyInbound(
            makeTombstone(id: targetID, hlcTime: 1000),
            syncedTable: lwwTable, storage: storage)

        // Other row's skew entry must be untouched.
        let otherSkewCount = try await skewQueueCount(rowKey: otherID, storage: storage)
        #expect(otherSkewCount == 1,
                "tombstone purge must not affect skew entries for different rowKey")

        // Other row's parked outbox entry must be untouched.
        let otherParkedCount = try await parkedOutboxCount(rowKey: otherID, storage: storage)
        #expect(otherParkedCount == 1,
                "tombstone purge must not affect parked outbox entries for different rowKey")
    }
}
