// SlotFencingScenarioSupport.swift
//
// Helpers shared by the SlotFencingScenarios pieces: the suite's own test zone, a
// no-sleep SlotClaimOperation and a DeviceSlot builder.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - Module-level helpers
//
// Named with the "p4m3" prefix so they stay distinct from the internal slot
// helpers in SlotRegistryFixtures.swift (makeSlot, makeClaimOp), which share
// this test module.
// ─────────────────────────────────────────────────────────────────────────────

/// A dedicated test zone for the unit tests in SlotFencingScenarios. It is separate
/// from the TwoEstateFixture convergence zone, so cross-test state does not leak
/// when both run.
let p4m3ZoneID = CKRecordZone.ID(
    zoneName: "CVK-P4-M3-Fencing",
    ownerName: CKCurrentUserDefaultName
)

/// Build a no-sleep SlotClaimOperation against the test zone.
/// rng: { 0.5 } makes backoff deterministic; sleep: { _ in } makes it instant.
func p4m3ClaimOp(
    database: FakeCloudKitDatabase,
    deviceUUID: UUID = UUID(),
    maxAttempts: Int = 8,
    clock: @Sendable @escaping () -> Date = { Date() }
) -> SlotClaimOperation {
    SlotClaimOperation(
        database: database,
        zoneID: p4m3ZoneID,
        deviceUUID: deviceUUID,
        maxAttempts: maxAttempts,
        rng: { 0.5 },
        clock: clock,
        sleep: { _ in }
    )
}

/// Build a DeviceSlot value for registry snapshot seeding.
/// `lastActiveHLC: .zero` + recent `claimedAt` = recently-claimed ghost (non-evictable).
func p4m3Slot(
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
