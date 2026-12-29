// EpochFenceTests.swift
//
// Tests for EpochFence.heartbeat on the push path: stale epoch, missing slot,
// and per-record fetch and save failures. Uses FakeCloudKitDatabase.

import Testing
import Foundation
import CloudKit
@testable import ConvergenceKitCloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

// MARK: - Test helpers

private let testZoneID = CKRecordZone.ID(
    zoneName: "TestEstate",
    ownerName: CKCurrentUserDefaultName
)

// MARK: - Epoch fence tests

@Suite("Epoch fence — push-path verification")
struct EpochFenceTests {

    /// An unknown-item result means the slot no longer exists and requires re-enrollment.
    @Test("missing slot result maps unknownItem to reenrollRequired")
    func missingSlotResultRequiresReenrollment() async {
        let db = FakeCloudKitDatabase()
        let identity = DeviceIdentity(
            deviceUUID: UUID(),
            slot: 4,
            epoch: 3,
            claimedAt: Date()
        )

        do {
            try await EpochFence.heartbeat(
                identity: identity,
                currentHLC: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 4),
                database: db,
                zoneID: testZoneID
            )
            Issue.record("expected reenrollRequired")
        } catch SyncError.reenrollRequired(let slot, let staleEpoch, let currentEpoch) {
            #expect(slot == 4)
            #expect(staleEpoch == 3)
            #expect(currentEpoch == 0)
        } catch {
            Issue.record("expected reenrollRequired, got \(error)")
        }
    }

    /// Other per-record fetch failures remain transport failures.
    @Test("non-unknown fetch result failure maps to transportFailure")
    func fetchFailureRemainsTransportFailure() async {
        let db = FakeCloudKitDatabase()
        await db.failNextFetchResult(with: .networkFailure)
        let identity = DeviceIdentity(
            deviceUUID: UUID(),
            slot: 4,
            epoch: 3,
            claimedAt: Date()
        )

        do {
            try await EpochFence.heartbeat(
                identity: identity,
                currentHLC: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 4),
                database: db,
                zoneID: testZoneID
            )
            Issue.record("expected transportFailure")
        } catch SyncError.transportFailure {
            // Correct.
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }

    /// A missing dictionary entry is not the same as CloudKit unknownItem.
    @Test("missing fetch dictionary entry maps to transportFailure")
    func missingFetchResultRemainsTransportFailure() async {
        let db = FakeCloudKitDatabase()
        await db.omitNextFetchResultOnce()
        let identity = DeviceIdentity(
            deviceUUID: UUID(),
            slot: 4,
            epoch: 3,
            claimedAt: Date()
        )

        do {
            try await EpochFence.heartbeat(
                identity: identity,
                currentHLC: HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 4),
                database: db,
                zoneID: testZoneID
            )
            Issue.record("expected transportFailure")
        } catch SyncError.transportFailure {
            // Correct.
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }

    /// If the slot's epoch on CloudKit has been bumped (evicted while away),
    /// EpochFence.heartbeat must throw reenrollRequired BEFORE any outbox processing.
    @Test("fence-epoch-mismatch: stale epoch → reenrollRequired before outbox read")
    func fenceRejectsSupersededEpoch() async throws {
        let db = FakeCloudKitDatabase()

        // Seed slot 3 with epoch 1 (what this device thinks it owns)
        let slot3 = makeSlot(
            slotNumber: 3,
            epoch: 1,
            lastActiveHLC: HLC(physicalTime: 500, logicalCount: 0, nodeID: 3)
        )
        let record3 = SlotRecordMapping.record(from: slot3, zoneID: testZoneID)
        await db.seed(record: record3)

        // Simulate eviction: another device bumped epoch to 2 while we were away.
        let recordID3 = SlotRecordMapping.recordID(slot: 3, zoneID: testZoneID)
        await db.bumpEpoch(for: recordID3, to: 2)

        // Device thinks it has slot=3, epoch=1 (stale)
        let staleIdentity = DeviceIdentity(
            deviceUUID: UUID(),
            slot: 3,
            epoch: 1,
            claimedAt: Date()
        )
        let currentHLC = HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 3)

        var caughtError: SyncError? = nil
        do {
            try await EpochFence.heartbeat(
                identity: staleIdentity,
                currentHLC: currentHLC,
                database: db,
                zoneID: testZoneID
            )
            Issue.record("expected reenrollRequired to be thrown")
        } catch let err as SyncError {
            caughtError = err
        } catch {
            Issue.record("expected SyncError, got \(error)")
        }

        guard case .reenrollRequired(let slot, let staleEpoch, let currentEpoch) = caughtError else {
            Issue.record("expected .reenrollRequired, got \(String(describing: caughtError))")
            return
        }
        #expect(slot == 3)
        #expect(staleEpoch == 1)
        #expect(currentEpoch == 2)
    }

    /// Heartbeat must inspect the requested record's save result.
    @Test("per-record heartbeat failure surfaces transportFailure")
    func heartbeatSaveFailureSurfacesTransportFailure() async {
        let db = FakeCloudKitDatabase()
        let slot = makeSlot(slotNumber: 6, epoch: 1)
        let record = SlotRecordMapping.record(from: slot, zoneID: testZoneID)
        await db.seed(record: record)
        await db.failNextSaveResult(with: .networkFailure)
        let identity = DeviceIdentity(
            deviceUUID: slot.deviceUUID,
            slot: slot.slot,
            epoch: slot.epoch,
            claimedAt: slot.claimedAt
        )

        do {
            try await EpochFence.heartbeat(
                identity: identity,
                currentHLC: HLC(physicalTime: 2_000, logicalCount: 0, nodeID: 6),
                database: db,
                zoneID: testZoneID
            )
            Issue.record("expected transportFailure")
        } catch SyncError.transportFailure {
            // Correct.
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }

    /// A per-record heartbeat CAS loss means the slot changed after fetch.
    @Test("per-record heartbeat serverRecordChanged requires reenrollment")
    func heartbeatCASLossRequiresReenrollment() async {
        let db = FakeCloudKitDatabase()
        let slot = makeSlot(slotNumber: 7, epoch: 2)
        let record = SlotRecordMapping.record(from: slot, zoneID: testZoneID)
        await db.seed(record: record)
        await db.failNextSaveResult(with: .serverRecordChanged)
        let identity = DeviceIdentity(
            deviceUUID: slot.deviceUUID,
            slot: slot.slot,
            epoch: slot.epoch,
            claimedAt: slot.claimedAt
        )

        do {
            try await EpochFence.heartbeat(
                identity: identity,
                currentHLC: HLC(physicalTime: 2_000, logicalCount: 0, nodeID: 7),
                database: db,
                zoneID: testZoneID
            )
            Issue.record("expected reenrollRequired")
        } catch SyncError.reenrollRequired(let slotNumber, let staleEpoch, let currentEpoch) {
            #expect(slotNumber == 7)
            #expect(staleEpoch == 2)
            #expect(currentEpoch == 3)
        } catch {
            Issue.record("expected reenrollRequired, got \(error)")
        }
    }

    /// Missing heartbeat acknowledgement must fail closed.
    @Test("missing heartbeat save result surfaces transportFailure")
    func missingHeartbeatSaveResultSurfacesTransportFailure() async {
        let db = FakeCloudKitDatabase()
        let slot = makeSlot(slotNumber: 8, epoch: 1)
        let record = SlotRecordMapping.record(from: slot, zoneID: testZoneID)
        await db.seed(record: record)
        await db.omitNextSaveResultOnce()
        let identity = DeviceIdentity(
            deviceUUID: slot.deviceUUID,
            slot: slot.slot,
            epoch: slot.epoch,
            claimedAt: slot.claimedAt
        )

        do {
            try await EpochFence.heartbeat(
                identity: identity,
                currentHLC: HLC(physicalTime: 2_000, logicalCount: 0, nodeID: 8),
                database: db,
                zoneID: testZoneID
            )
            Issue.record("expected transportFailure")
        } catch SyncError.transportFailure {
            // Correct.
        } catch {
            Issue.record("expected transportFailure, got \(error)")
        }
    }
}
