// ConvergenceScenarios+TombstonesAndSlots.swift
//
// ConvergenceScenarios (e) and (f): a delete propagates as a tombstone that a stale
// edit cannot overwrite, and both estates claim distinct registry slots.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKitCloudKit

extension ConvergenceScenarios {

    // MARK: - (e) Tombstone propagation

    /// Delete on A removes the row on B; a stale edit from B (lower HLC) does not
    /// resurrect the deleted row (A6 stale-resurrect protection via tombstone HLC
    /// persisting in _ck_sync_meta after the hard-delete).
    ///
    /// Assertions are sync-meta based (not user-table queries): `_ck_sync_meta` is the
    /// stale-resurrect gate and outlives the hard-delete. `applyInbound`'s LWW delete
    /// arm writes is_deleted=1 and the larger of the incoming and stored tombstone
    /// HLCs (nothing for a delete it drops), and the LWW upsert gate reads that HLC
    /// (the pull's batch preload, else `readSyncHLC`) to reject stale resurrects.
    @Test("(e) tombstone propagation: delete on A removes on B; stale B edit rejected")
    func tombstonePropagates() async throws {
        let fixture = try await TwoEstateFixture.make()

        let sharedID = UUID()

        // A writes the row; B pulls it from A via first convergence round.
        try await fixture.writeA(row: ["id": .uuid(sharedID), "title": .text("initial"), "value": .int(1)])
        _ = try await fixture.engineA.push()
        _ = try await fixture.engineB.pull()

        // B's sync-meta must show the live row (is_deleted=0).
        let metaB_before = try await fixture.syncMetaB(table: "items")
        #expect(metaB_before.count == 1, "B must have 1 sync-meta entry after initial pull")
        #expect(metaB_before.first?["is_deleted"] == .int(0),
                "initial sync-meta entry must have is_deleted=0 (live row)")

        // A deletes the row (triggers observer → outbox delete / tombstone entry).
        _ = try await fixture.storageA.rowStore.delete(
            table: "items",
            where: .eq(Column(table: "items", name: "id"), .uuid(sharedID))
        )
        // The push above emptied A's outbox, so an entry for the row is the delete's
        // tombstone. Wait for it before pushing; the deadline only bounds a failure.
        _ = try await waitUntil {
            try await OutboxStore.readBatch(from: fixture.storageA)
                .contains { $0.rowKey == sharedID.uuidString }
        }

        // A pushes the tombstone; B pulls it.
        _ = try await fixture.engineA.push()
        _ = try await fixture.engineB.pull()

        // B's _ck_sync_meta must record is_deleted=1 (A6 tombstone HLC preserved).
        // applyInbound writes the tombstone HLC to sync-meta whether or not the row
        // was found in the user table (the side table is the gate).
        let metaB_after = try await fixture.syncMetaB(table: "items")
        #expect(metaB_after.count == 1,
                "B must still have exactly 1 sync-meta entry (tombstone replaces live)")
        let tombstoneEntry = metaB_after.first {
            if case .text(let s) = $0["primary_key"] {
                return s == sharedID.uuidString
            }
            return false
        }
        #expect(tombstoneEntry != nil, "B's _ck_sync_meta must have a tombstone entry (A6)")
        #expect(tombstoneEntry?["is_deleted"] == .int(1),
                "tombstone entry must have is_deleted=1 (A6 stale-resurrect guard)")

        // Save the tombstone HLC so we can verify the stale resurrect did not
        // overwrite it in sync-meta.
        let tombstoneHLC = tombstoneEntry?["sync_hlc"]

        // Stale resurrect: call applyInbound directly with HLC(physicalTime=1),
        // which is always lower than any real engine HLC (wall-clock milliseconds ≫ 1).
        // The LWW gate reads the tombstone HLC from _ck_sync_meta and must reject this.
        let staleResurrect = DecodedRecord(
            table: "items",
            rowKey: sharedID,
            values: ["id": .uuid(sharedID), "title": .text("stale-resurrect"), "value": .int(999)],
            syncMeta: SyncMeta(
                hlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1),
                schemaVersion: 1,
                kitID: "TestKit"
            )
        )
        let staleTable = SyncedTable(
            name: "items",
            primaryKeyColumn: "id",
            conflictPolicy: .lastWriterWinsByHLC
        )
        try await fixture.engineB.stateActor.applyInbound(
            staleResurrect,
            syncedTable: staleTable,
            storage: fixture.storageB
        )

        // A6: sync-meta must still show is_deleted=1 and the tombstone HLC must not
        // have been overwritten by the stale resurrect attempt.
        let metaB_stale = try await fixture.syncMetaB(table: "items")
        #expect(metaB_stale.first?["is_deleted"] == .int(1),
                "tombstone must persist in sync-meta after stale resurrect attempt (A6)")
        #expect(metaB_stale.first?["sync_hlc"] == tombstoneHLC,
                "tombstone HLC must not be overwritten by stale resurrect (A6 gate)")
    }

    // MARK: - (f) Slot registry CAS

    /// Both estates share the same CloudZoneFake. enable() on each estate
    /// runs SlotClaimOperation against the fake — one claim succeeds for slot 1
    /// and one for slot 2 (or any two distinct slots). Both claims are valid
    /// because the slot registry uses CAS via object identity in the fake.
    ///
    /// This verifies that the shared fake correctly arbitrates concurrent slot
    /// claims using the same logic as FakeCloudKitDatabase (FakeCloudKitDatabase.swift).
    @Test("(f) slot registry: both estates claim distinct slots via CAS")
    func slotRegistryCASBothEstates() async throws {
        // TwoEstateFixture.make() calls enable() on both engines, which both run
        // SlotClaimOperation. Estate A claims slot 1; estate B claims a different slot.
        let fixture = try await TwoEstateFixture.make()

        // Read the claimed identities from each engine's state actor.
        let identityA = await fixture.engineA.stateActor.currentIdentity
        let identityB = await fixture.engineB.stateActor.currentIdentity

        #expect(identityA != nil, "estate A must have a claimed identity")
        #expect(identityB != nil, "estate B must have a claimed identity")

        if let a = identityA, let b = identityB {
            #expect(a.slot != b.slot,
                    "both estates must claim distinct slots via CAS (A=\(a.slot) B=\(b.slot))")
            #expect((1...15).contains(a.slot), "A's slot must be in the valid range 1–15")
            #expect((1...15).contains(b.slot), "B's slot must be in the valid range 1–15")
        }

        // Sanity check: a simple push/pull round with the correctly-slotted engines.
        let id = UUID()
        try await fixture.writeA(row: ["id": .uuid(id), "title": .text("slot-test"), "value": .int(42)])
        try await fixture.runConvergence(rounds: 1)

        let onB = try await fixture.queryB(id: id)
        #expect(onB?["title"] == .text("slot-test"),
                "A's write must propagate to B via the slot-registered engines")
    }
}
