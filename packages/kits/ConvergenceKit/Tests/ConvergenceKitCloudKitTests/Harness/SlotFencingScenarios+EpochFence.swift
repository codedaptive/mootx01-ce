// SlotFencingScenarios+EpochFence.swift
//
// SlotFencingScenarios (3a) and (3b): the epoch fence rejects a stale device before
// any record lands, and re-enrollment remints the outbox above every earlier HLC.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

/// Extract the HLC nodeID from an OutboxEntry's full-width wire HLC.
/// Applies to OUTBOX ENTRIES where hlcWireBytes = Data(hlc.wireBytes).
/// Matches nodeID(ofWireBytes:) in SlotRegistryFixtures.swift:23 so assertions are
/// comparable.
private func p4m3NodeIDOf(_ hlcWireBytes: Data) -> Int {
    Int((try? HLC(wireBytes: [UInt8](hlcWireBytes)))?.nodeID ?? -1)
}

/// Build a storage backend with the ConvergenceKit outbox side-schema applied.
/// Used by the remint unit test (3b) to create an outbox without a live engine.
private func p4m3Storage() async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    try await storage.open(schema: SchemaDeclaration(
        kitID: "Test",
        version: 1,
        tables: [TableDeclaration(
            name: "items",
            columns: [
                .uuid("id"),
                ColumnDeclaration(name: "title", type: .text, nullable: true),
                ColumnDeclaration(name: "value", type: .int,  nullable: true),
            ],
            primaryKey: ["id"]
        )]
    ))
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

extension SlotFencingScenarios {

    // ─────────────────────────────────────────────────────────────────────────
    // Scenario 3a: EpochFence rejects BEFORE any record reaches the cloud
    // ─────────────────────────────────────────────────────────────────────────

    /// A device holds stale identity (slot=5, epoch=1). The shared cloud has
    /// slot 5 at epoch=2 (bumped while the device was inactive). EpochFence.heartbeat
    /// detects the mismatch at step 3b and throws reenrollRequired BEFORE step 4
    /// (heartbeat save). Zero data records land in the cloud.
    ///
    /// This directly tests A5: the fence fires at the epoch check (a
    /// metadata operation), NOT after outbox entries have been pushed under the stale
    /// nodeID. Silent LWW divergence requires two devices to share a nodeID; this
    /// gate prevents that from ever happening.
    @Test("(3a) epoch fence: reenrollRequired thrown BEFORE any record reaches cloud (A5, N2)")
    func staleFenceBeforeAnyRecordLands() async throws {
        let cloud = CloudZoneFake()

        // Seed slot 5 at epoch=2 (another device evicted and re-claimed it).
        let bumpedID = SlotRecordMapping.recordID(slot: 5, zoneID: p4m3ZoneID)
        let bumped = CKRecord(recordType: SlotRecordMapping.recordType, recordID: bumpedID)
        bumped["device_uuid"]     = UUID().uuidString as CKRecordValue
        bumped["epoch"]           = Int64(2) as CKRecordValue
        bumped["last_active_hlc"] = Int64(0) as CKRecordValue
        bumped["claimed_at"]      = SlotRecordMapping.iso8601.string(from: Date()) as CKRecordValue
        await cloud.seed(record: bumped)

        // Stale identity: this device believes it owns slot=5 at epoch=1.
        let staleIdentity = DeviceIdentity(deviceUUID: UUID(), slot: 5, epoch: 1, claimedAt: Date())
        let currentHLC    = HLC(physicalTime: 1_000, logicalCount: 0, nodeID: 5)

        // Count data records before the fence call — must remain zero after.
        let countBefore = await cloud.dataRecordCount(in: p4m3ZoneID)
        #expect(countBefore == 0, "cloud must have zero data records before the fence call")

        // EpochFence.heartbeat: step 3b fires (remote epoch=2, local epoch=1) →
        // throws reenrollRequired. Step 4 (heartbeat CAS save) never executes.
        var caughtError: SyncError? = nil
        do {
            try await EpochFence.heartbeat(
                identity: staleIdentity,
                currentHLC: currentHLC,
                database: cloud,
                zoneID: p4m3ZoneID
            )
            Issue.record("expected .reenrollRequired but EpochFence.heartbeat completed without error")
        } catch let err as SyncError {
            caughtError = err
        } catch {
            Issue.record("expected SyncError, got: \(error)")
        }

        guard case .reenrollRequired(let slot, let staleEpoch, let currentEpoch) = caughtError else {
            Issue.record("expected .reenrollRequired, got \(String(describing: caughtError))")
            return
        }
        #expect(slot         == 5, "fence must identify the correct slot")
        #expect(staleEpoch   == 1, "fence must report the local (stale) epoch")
        #expect(currentEpoch == 2, "fence must report the remote (current) epoch")

        // A5 invariant: zero data records landed before the fence fired.
        let countAfter = await cloud.dataRecordCount(in: p4m3ZoneID)
        #expect(countAfter == 0,
                "A5/N2: zero data records must reach the cloud before reenrollRequired fires")
    }

    // ─────────────────────────────────────────────────────────────────────────
    // Scenario 3b: Re-enrollment remints outbox; reminted HLCs > pre-eviction HLCs
    // ─────────────────────────────────────────────────────────────────────────

    /// After re-enrollment, OutboxStore.remintAll() must:
    ///   (a) change all entry nodeIDs to the new slot's nodeID,
    ///   (b) preserve entry count,
    ///   (c) maintain ascending order,
    ///   (d) produce HLCs strictly greater than every pre-eviction HLC (A2).
    ///
    /// Violation of (d) would allow a receiving estate to apply re-enrolled records
    /// BEFORE the old identity's writes in LWW order, creating stale-wins outcomes
    /// that differ across replicas.
    @Test("(3b) remint: new nodeID on all entries; reminted HLCs strictly > all pre-eviction HLCs (A2)")
    func reEnrollRemintNodeIDAndOrdering() async throws {
        let storage = try await p4m3Storage()
        let now = Date()
        let baseNowMs = EpochMillis.from(now)

        // Seed 5 outbox entries under old slot nodeID=5.
        let oldNodeID = Int32(5)
        var gen = HLCGenerator(nodeID: oldNodeID)
        var originalHLCs: [HLC] = []
        for i in 0..<5 {
            let hlc = try gen.send(now: baseNowMs + Int64(i))
            originalHLCs.append(hlc)
            let entry = OutboxEntry(
                id:         UUID(),
                tableName:  "items",
                rowKey:     UUID().uuidString,
                event:      .insert,
                valuesData: nil,
                hlcWireBytes: Data(hlc.wireBytes),
                enqueuedAt: ISO8601DateFormatter().string(from: now)
            )
            try await OutboxStore.append(entry: entry, to: storage)
        }
        let originalMaxHLC = originalHLCs.max()!

        // Verify pre-remint: all 5 entries carry nodeID=5.
        let before = try await OutboxStore.readBatch(from: storage)
        #expect(before.count == 5)
        for entry in before {
            let nid = p4m3NodeIDOf(entry.hlcWireBytes)
            #expect(nid == 5, "pre-remint: expected nodeID 5, got \(nid)")
        }

        // Remint under new slot nodeID=9. nowMillis advanced +10 s to guarantee
        // the HLCGenerator seeds above the original entries' physical times (A2).
        let newNodeID    = Int32(9)
        let remintNowMs  = baseNowMs + 10_000
        try await OutboxStore.remintAll(from: storage, newNodeID: newNodeID, nowMillis: remintNowMs)

        let after = try await OutboxStore.readBatch(from: storage)

        // (b) Entry count preserved.
        #expect(after.count == 5, "remintAll must preserve the entry count")

        // (a) All entries now carry nodeID=9.
        for entry in after {
            let nid = p4m3NodeIDOf(entry.hlcWireBytes)
            #expect(nid == Int(newNodeID), "post-remint: expected nodeID \(newNodeID), got \(nid)")
        }

        let remintedHLCs = after.map { (try? HLC(wireBytes: [UInt8]($0.hlcWireBytes))) ?? .zero }

        // (c) Ascending order preserved (chronological integrity for the push drain).
        for i in 0..<(remintedHLCs.count - 1) {
            #expect(remintedHLCs[i] < remintedHLCs[i + 1],
                    "reminted HLCs must be in ascending order")
        }

        // (d) Every reminted HLC is strictly greater than the pre-eviction maximum (A2).
        // This ensures re-enrolled records WIN LWW against any historical writes from
        // the old nodeID — no stale-re-send-beats-new-write confusion.
        for (i, reminted) in remintedHLCs.enumerated() {
            #expect(reminted > originalMaxHLC,
                    "reminted HLC[\(i)] must exceed the pre-eviction maximum (A2 ordering contract)")
        }
    }
}
