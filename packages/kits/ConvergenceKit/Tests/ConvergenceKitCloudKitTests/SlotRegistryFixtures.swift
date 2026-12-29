// SlotRegistryFixtures.swift
//
// Shared helpers for the slot registry tests (SlotRegistryTests.swift,
// SlotClaimTests+TransportFailures.swift, EpochFenceTests.swift, RemintTests.swift).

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

/// HLC nodeID decoded from an OutboxEntry's full-width wire HLC.
func nodeID(ofWireBytes wire: Data) -> Int {
    Int((try? HLC(wireBytes: [UInt8](wire)))?.nodeID ?? -1)
}

/// Make a DeviceSlot for use as a fake registry entry.
func makeSlot(
    slotNumber: Int,
    epoch: Int64 = 1,
    deviceUUID: UUID = UUID(),
    lastActiveHLC: HLC = HLC.zero,
    claimedAt: Date = Date()
) -> DeviceSlot {
    DeviceSlot(
        slot: slotNumber,
        epoch: epoch,
        deviceUUID: deviceUUID,
        lastActiveHLC: lastActiveHLC,
        claimedAt: claimedAt
    )
}

/// Make a no-sleep SlotClaimOperation for deterministic tests.
func makeClaimOp(
    database: FakeCloudKitDatabase,
    deviceUUID: UUID = UUID(),
    maxAttempts: Int = 5
) -> SlotClaimOperation {
    SlotClaimOperation(
        database: database,
        zoneID: testZoneID,
        deviceUUID: deviceUUID,
        maxAttempts: maxAttempts,
        rng: { 0.5 },              // fixed jitter → deterministic backoff
        clock: { Date() },
        sleep: { _ in }            // no-op sleep → tests don't wait
    )
}
