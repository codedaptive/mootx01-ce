// EnableEpochReenrollmentTests.swift
//
// SPEC B-13 item 5 at enable time. The claimed registry record decides whether
// this device's stored (slot, epoch) is superseded. A different slot, or the
// same device UUID and slot at a higher registry epoch, re-mints the surviving
// pending entries once, excluding every B-19 fenced key, before the identity is
// saved. A failed remint leaves the old identity persisted, so the next enable
// detects the supersession again. An unchanged (slot, epoch) re-mints nothing.
//
// Every engine enables through the actor's own `enable` and then detaches its
// drain debouncer, so no automatic push can race an assertion. Nothing sleeps.
//
// The fixture values and helpers are in EnableEpochReenrollmentTestSupport.swift;
// the tests where a remint or the slot claim fails are in
// EnableEpochReenrollmentTests+Failures.swift.

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

// MARK: - Helpers

/// The full-width HLC an outbox entry carries.
private func entryHLC(_ entry: OutboxEntry) -> HLC {
    (try? HLC(wireBytes: [UInt8](entry.hlcWireBytes))) ?? .zero
}

// MARK: - Suite

@Suite("EnableEpochReenrollmentTests: enable-time re-enrolment on a superseded registry epoch (SPEC B-13 item 5)")
struct EnableEpochReenrollmentTests {

    @Test("same slot, higher registry epoch: pending entries are re-minted once, and a repeat enable does not re-mint")
    func sameSlotHigherEpochRemintsOnce() async throws {
        let storage = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let claimed = try await claimFirstSlot(cloud, storage: storage)
        let seeded = try await appendPendingRows(storage, count: 3, nodeID: Int32(claimed.slot))
        await seedSlot(cloud, slot: claimed.slot, owner: claimed.deviceUUID, epoch: claimed.epoch + 1)

        let superseded = await freshEngine(cloud)
        try await enableDetached(superseded, storage: storage)
        let reminted = try await pendingEntries(storage)

        #expect(reminted.count == seeded.count, "a remint keeps the entry count")
        #expect(Set(reminted.map(\.id)).isDisjoint(with: Set(seeded.map(\.id))),
                "every surviving entry is re-minted under a new id")
        let seededMax = seeded.map(entryHLC).max() ?? .zero
        #expect(reminted.allSatisfy { entryHLC($0) > seededMax },
                "re-minted HLCs are later than every pre-enable HLC")
        let persisted = try await storedIdentity(storage)
        #expect(persisted?.epoch == claimed.epoch + 1, "the registry epoch is persisted")
        #expect(persisted?.slot == claimed.slot, "the same slot is kept")
        let pushedAtEnable = await cloud.dataModifyCallCount
        #expect(pushedAtEnable == 0, "enable neither pushes nor pulls under the old identity")
        try await superseded.disable()

        let repeated = await freshEngine(cloud)
        try await enableDetached(repeated, storage: storage)
        let afterRepeat = try await pendingEntries(storage)
        #expect(Set(afterRepeat.map(\.id)) == Set(reminted.map(\.id)),
                "a repeat enable at the current epoch re-mints nothing")
        try await repeated.disable()
    }

    @Test("slot change to another owner: pending entries are re-minted once under the new node id")
    func slotChangeRemintsOnceUnderNewNodeID() async throws {
        let storage = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let claimed = try await claimFirstSlot(cloud, storage: storage)
        let seeded = try await appendPendingRows(storage, count: 3, nodeID: Int32(claimed.slot))
        await seedSlot(cloud, slot: claimed.slot, owner: UUID(), epoch: claimed.epoch + 1)

        let moved = await freshEngine(cloud)
        try await enableDetached(moved, storage: storage)
        let newIdentity = try await storedIdentity(storage)
        let reminted = try await pendingEntries(storage)

        #expect(newIdentity?.slot != claimed.slot, "the taken slot is replaced by a free one")
        #expect(reminted.count == seeded.count, "a remint keeps the entry count")
        #expect(Set(reminted.map(\.id)).isDisjoint(with: Set(seeded.map(\.id))),
                "every surviving entry is re-minted under a new id")
        if let newSlot = newIdentity?.slot {
            #expect(reminted.allSatisfy { entryHLC($0).nodeID == Int32(newSlot) },
                    "every re-minted entry carries the newly claimed node id")
        }
        try await moved.disable()
    }

    @Test("unchanged slot and epoch: enable keeps the pending entries and their HLCs exactly as they were")
    func unchangedEpochLeavesEntriesAlone() async throws {
        let storage = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let claimed = try await claimFirstSlot(cloud, storage: storage)
        let seeded = try await appendPendingRows(storage, count: 3, nodeID: Int32(claimed.slot))

        let again = await freshEngine(cloud)
        try await enableDetached(again, storage: storage)
        let unchanged = try await pendingEntries(storage)

        #expect(Set(unchanged.map(\.id)) == Set(seeded.map(\.id)), "no entry is re-minted")
        #expect(Set(unchanged.map(\.hlcWireBytes)) == Set(seeded.map(\.hlcWireBytes)), "no HLC changes")
        #expect(try await storedIdentity(storage) == claimed, "the stored identity is unchanged")
        try await again.disable()
    }

    @Test("same slot, higher registry epoch: a fenced key's pending entry is not re-minted and does not survive enable")
    func fencedKeyIsExcludedOnSameSlotPath() async throws {
        let storage = try await TwoEstateFixture.makeStorage()
        let cloud = CloudZoneFake()
        let claimed = try await claimFirstSlot(cloud, storage: storage)
        let liveA = try await appendPending(storage, rowKey: UUID(), nodeID: Int32(claimed.slot))
        let liveB = try await appendPending(storage, rowKey: UUID(), nodeID: Int32(claimed.slot),
                                            physicalTime: seededPhysicalTime + 1)
        let fencedKey = UUID()
        let fenced = try await appendPending(storage, rowKey: fencedKey, nodeID: Int32(claimed.slot),
                                             physicalTime: seededPhysicalTime + 2)
        try await storage.transaction(isolation: .serializable) { txn in
            _ = try await OutboundFenceStore.fenceEntries(
                tableName: "items", rowKeys: [fencedKey],
                in: txn, sideTable: CKSideSchema.outboundFenceTable)
        }
        await seedSlot(cloud, slot: claimed.slot, owner: claimed.deviceUUID, epoch: claimed.epoch + 1)

        let superseded = await freshEngine(cloud)
        try await enableDetached(superseded, storage: storage)
        let survivors = try await pendingEntries(storage)

        #expect(!survivors.contains { $0.rowKey == fenced.rowKey },
                "a B-19 fenced key leaves no pending entry after enable")
        #expect(Set(survivors.map(\.id)).isDisjoint(with: [liveA.id, liveB.id]),
                "the unfenced entries are re-minted under new ids")
        #expect(survivors.count == 2, "only the two unfenced entries survive")
        let pushedAtEnable = await cloud.dataModifyCallCount
        #expect(pushedAtEnable == 0, "enable pushes nothing, so the fenced key reaches no record")
        try await superseded.disable()
    }
}
