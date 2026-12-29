// SlotRegistryTests.swift
//
// Tests for the CloudKit slot registry claim flow: CAS races and eviction.
// Epoch fencing is tested in EpochFenceTests.swift and outbox re-mint in
// RemintTests.swift; the fake is FakeCloudKitDatabase.swift and the shared
// helpers are in SlotRegistryFixtures.swift. The claim flow's transport-failure
// tests are in SlotClaimTests+TransportFailures.swift.
//
// The tests use FakeCloudKitDatabase (a pure in-process actor) so they run
// without a CloudKit container or network. FakeCloudKitDatabase implements
// real CAS semantics using Swift object identity: a fetched record is the same
// CKRecord instance as the one in the store; a freshly-created record is a
// different object. Saving the same instance (mutation-in-place eviction) passes
// the CAS check; saving a different instance for the same slot ID fails with
// serverRecordChanged, matching production behavior.
//
// Coverage includes:
//   1. claim-free-slot        — empty registry → slot 1 claimed
//   2. same-device reuse      — existing and saturated registries perform zero writes
//   3. claim-race-retries     — two concurrent claims → each wins a distinct slot
//   4. exhaustion             — all 15 slots active → slotExhausted thrown
//   5. eviction+epoch-bump    — ghost slot → evicted, epoch bumped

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

// MARK: - Tests

@Suite("Slot registry — claim flow")
struct SlotClaimTests {

    /// Slot registry identifiers must satisfy CloudKit's letter-leading rule.
    @Test("slot identifiers begin with a letter")
    func slotIdentifiersBeginWithLetter() {
        let id = SlotRecordMapping.recordID(slot: 1, zoneID: testZoneID)
        #expect(SlotRecordMapping.recordType == "ck_device_slot")
        #expect(id.recordName == "slot_1")
        #expect(SlotRecordMapping.recordType.first?.isLetter == true)
        #expect(id.recordName.first?.isLetter == true)
    }

    /// Empty registry → claim succeeds and returns slot 1 (lowest free).
    @Test("claim-free-slot: empty registry → slot 1")
    func claimFreeSlot() async throws {
        let db = FakeCloudKitDatabase()
        let deviceUUID = UUID()
        let op = makeClaimOp(database: db, deviceUUID: deviceUUID)

        let claimed = try await op.claim(preferring: nil)

        #expect(claimed.slot == 1, "should claim the lowest free slot")
        #expect(claimed.epoch == 1, "fresh claim starts at epoch 1")
        #expect(claimed.deviceUUID == deviceUUID)
        #expect(claimed.lastActiveHLC == HLC.zero, "heartbeat happens at push time, not claim time")
    }

    @Test("an existing device claim is reused without a CloudKit mutation")
    func existingDeviceClaimIsReused() async throws {
        let db = FakeCloudKitDatabase()
        let deviceUUID = UUID()
        let existing = makeSlot(
            slotNumber: 7,
            epoch: 5,
            deviceUUID: deviceUUID,
            claimedAt: Date().addingTimeInterval(-300)
        )
        await db.seed(record: SlotRecordMapping.record(
            from: existing,
            zoneID: testZoneID
        ))
        let op = makeClaimOp(database: db, deviceUUID: deviceUUID)

        let claimed = try await op.claim(preferring: existing.slot)

        #expect(claimed.slot == existing.slot)
        #expect(claimed.epoch == existing.epoch)
        #expect(claimed.deviceUUID == existing.deviceUUID)
        #expect(claimed.lastActiveHLC == existing.lastActiveHLC)
        #expect(abs(claimed.claimedAt.timeIntervalSince(existing.claimedAt)) < 1)
        #expect(await db.modifyCallCount() == 0)
    }

    @Test("a saturated registry still reuses this device's existing claim")
    func saturatedRegistryReusesExistingDeviceClaim() async throws {
        let db = FakeCloudKitDatabase()
        let deviceUUID = UUID()
        let now = Date()
        var expectedSlot: DeviceSlot?
        for slotNumber in 1...15 {
            let slot = makeSlot(
                slotNumber: slotNumber,
                epoch: slotNumber == 13 ? 9 : 1,
                deviceUUID: slotNumber == 13 ? deviceUUID : UUID(),
                lastActiveHLC: HLC.zero,
                claimedAt: now
            )
            if slotNumber == 13 { expectedSlot = slot }
            await db.seed(record: SlotRecordMapping.record(
                from: slot,
                zoneID: testZoneID
            ))
        }
        let expected = try #require(expectedSlot)
        let op = makeClaimOp(database: db, deviceUUID: deviceUUID)

        let claimed = try await op.claim(preferring: 13)

        #expect(claimed.slot == expected.slot)
        #expect(claimed.epoch == expected.epoch)
        #expect(claimed.deviceUUID == expected.deviceUUID)
        #expect(claimed.lastActiveHLC == expected.lastActiveHLC)
        #expect(
            abs(claimed.claimedAt.timeIntervalSince(expected.claimedAt)) < 1
        )
        #expect(await db.modifyCallCount() == 0)
    }

    /// Two concurrent claims on an empty registry.
    /// One wins slot 1; the other gets serverRecordChanged, retries, and wins slot 2.
    /// Both end up with distinct slots.
    @Test("claim-race: two concurrent claims → distinct slots")
    func claimRace() async throws {
        let db = FakeCloudKitDatabase()
        let uuidA = UUID()
        let uuidB = UUID()
        let opA = makeClaimOp(database: db, deviceUUID: uuidA, maxAttempts: 8)
        let opB = makeClaimOp(database: db, deviceUUID: uuidB, maxAttempts: 8)

        // Run both claims concurrently via a task group.
        // FakeCloudKitDatabase is an actor: modifyRecords calls are serialized.
        // The first save for slot 1 succeeds; the second gets serverRecordChanged.
        // The loser retries, finds slot 1 occupied, claims slot 2.
        async let resultA = opA.claim(preferring: nil)
        async let resultB = opB.claim(preferring: nil)
        let (a, b) = try await (resultA, resultB)

        // Both should succeed with DIFFERENT slots.
        #expect(a.slot != b.slot, "concurrent claimers must land on distinct slots")
        #expect((1...15).contains(a.slot))
        #expect((1...15).contains(b.slot))

        // Both should have their own UUIDs.
        #expect(a.deviceUUID == uuidA)
        #expect(b.deviceUUID == uuidB)
    }

    /// A per-record CAS conflict is a normal lost race and must trigger retry.
    @Test("per-record serverRecordChanged retries the slot claim")
    func perRecordCASConflictRetries() async throws {
        let db = FakeCloudKitDatabase()
        await db.failNextSaveResult(with: .serverRecordChanged)
        let op = makeClaimOp(database: db, maxAttempts: 2)

        let claimed = try await op.claim(preferring: nil)

        #expect(claimed.slot == 1)
        #expect(await db.modifyCallCount() == 2)
    }

    /// All 15 slots occupied by recently-active devices → slotExhausted.
    @Test("exhaustion: all slots occupied → slotExhausted")
    func exhaustion() async throws {
        let db = FakeCloudKitDatabase()

        // Seed all 15 slots with active (non-evictable) devices.
        //
        // WHY HLC.zero + recent claimedAt:
        // HLC.packed keeps 40 bits of physicalTime, and current Unix milliseconds (~1.75 trillion
        // in 2026) do not fit in them. A non-zero packed physicalTime would read as about 35 years
        // old to the SlotTable eviction check. So lastActiveHLC = HLC.zero (the ghost path, not the
        // long-inactivity path), with claimedAt set to now, so the ghost window has not elapsed.
        // HLC.zero is excluded from long-inactivity candidates, so the slot is not evictable.
        let now = Date()
        for slotNumber in 1...15 {
            let slot = makeSlot(
                slotNumber: slotNumber,
                lastActiveHLC: HLC.zero,
                claimedAt: now
            )
            let record = SlotRecordMapping.record(from: slot, zoneID: testZoneID)
            await db.seed(record: record)
        }

        let op = makeClaimOp(database: db, maxAttempts: 3)

        await #expect(throws: SyncError.self) {
            _ = try await op.claim(preferring: nil)
        }

        // Verify the error is specifically slotExhausted.
        do {
            _ = try await op.claim(preferring: nil)
            Issue.record("expected slotExhausted to be thrown")
        } catch SyncError.slotExhausted {
            // correct
        } catch {
            Issue.record("expected SyncError.slotExhausted, got \(error)")
        }
    }

    /// One ghost slot present → claim evicts it and bumps the epoch.
    ///
    /// A ghost slot is: lastActiveHLC == .zero AND claimedAt older than SlotGhostWindow (1 hour).
    /// SlotTable fast-paths ghost eviction.
    @Test("eviction+epoch-bump: ghost slot → evicted with bumped epoch")
    func evictionAndEpochBump() async throws {
        let db = FakeCloudKitDatabase()

        // Fill slots 1–14 with active (non-evictable) devices.
        // Same HLC.zero + recent claimedAt pattern as the exhaustion test —
        // see exhaustion test comment for why this makes slots non-evictable.
        let now = Date()
        for slotNumber in 1...14 {
            let slot = makeSlot(
                slotNumber: slotNumber,
                lastActiveHLC: HLC.zero,
                claimedAt: now
            )
            let record = SlotRecordMapping.record(from: slot, zoneID: testZoneID)
            await db.seed(record: record)
        }

        // Slot 15: ghost (lastActiveHLC = .zero, claimedAt > 1 hour ago)
        let ghostClaimedAt = Date().addingTimeInterval(-(SlotGhostWindow + 60))
        let ghostSlot = makeSlot(
            slotNumber: 15,
            epoch: 3,
            lastActiveHLC: HLC.zero,
            claimedAt: ghostClaimedAt
        )
        let ghostRecord = SlotRecordMapping.record(from: ghostSlot, zoneID: testZoneID)
        await db.seed(record: ghostRecord)

        let newDeviceUUID = UUID()
        let op = makeClaimOp(database: db, deviceUUID: newDeviceUUID)

        let claimed = try await op.claim(preferring: nil)

        #expect(claimed.slot == 15, "should evict the ghost at slot 15")
        #expect(claimed.epoch == 4, "eviction bumps epoch from 3 to 4")
        #expect(claimed.deviceUUID == newDeviceUUID)
    }
}
