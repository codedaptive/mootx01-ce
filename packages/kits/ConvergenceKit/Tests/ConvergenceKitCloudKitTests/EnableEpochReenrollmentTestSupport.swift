// EnableEpochReenrollmentTestSupport.swift
//
// Fixture values and helpers shared by EnableEpochReenrollmentTests.swift and
// EnableEpochReenrollmentTests+Failures.swift: the private registry zone, the
// manifest, engines that enable with their drain debouncer detached, registry
// slot seeding, and pending outbox entries.

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

// MARK: - Fixture values

/// A zone private to this file, so no other suite's registry records share it.
private let epochZoneName = "CVK-EPOCH-REENROLL"

private let epochZoneID = CKRecordZone.ID(zoneName: epochZoneName, ownerName: CKCurrentUserDefaultName)

let epochManifest = SyncManifest(
    kitID: "TestKit",
    schemaVersion: 1,
    zoneIdentifier: epochZoneName,
    tables: [
        SyncedTable(
            name: "items",
            direction: .bidirectional,
            primaryKeyColumn: "id",
            conflictPolicy: .lastWriterWinsByHLC
        )
    ]
)

/// Physical time of the seeded pending entries. Far below the wall clock, so a
/// remint's fresh HLC is observably later than every seeded one.
let seededPhysicalTime: Int64 = 1_000

// MARK: - Helpers

/// A fresh engine over the shared fake cloud, not yet enabled.
func freshEngine(_ cloud: CloudZoneFake) async -> CloudKitSyncEngine {
    let engine = CloudKitSyncEngine(containerIdentifier: nil)
    await engine.stateActor.setTestDatabase(cloud)
    return engine
}

/// Enables through the actor, then detaches the drain debouncer that enable arms
/// when it finds leftover entries, so no automatic push can race the assertions.
func enableDetached(_ engine: CloudKitSyncEngine, storage: any Storage) async throws {
    try await engine.stateActor.enable(manifest: epochManifest, storage: storage)
    await engine.stateActor.detachDrainDebouncer()
}

/// Writes registry slot `slot` as `owner` at `epoch`. The record is claimed now and
/// never heartbeated, so the registry treats it as a recent ghost, not an eviction candidate.
func seedSlot(_ cloud: CloudZoneFake, slot: Int, owner: UUID, epoch: Int64) async {
    let deviceSlot = DeviceSlot(
        slot: slot,
        epoch: epoch,
        deviceUUID: owner,
        lastActiveHLC: .zero,
        claimedAt: Date()
    )
    await cloud.seed(record: SlotRecordMapping.record(from: deviceSlot, zoneID: epochZoneID))
}

/// Appends a pending entry for `rowKey` minted under `nodeID`, through the production append.
func appendPending(
    _ storage: any Storage,
    rowKey: UUID,
    nodeID: Int32,
    physicalTime: Int64 = seededPhysicalTime
) async throws -> OutboxEntry {
    let hlc = HLC(physicalTime: physicalTime, logicalCount: 0, nodeID: nodeID)
    let entry = OutboxEntry(
        id: UUID(),
        tableName: "items",
        rowKey: rowKey.uuidString,
        event: .insert,
        valuesData: nil,
        hlcWireBytes: Data(hlc.wireBytes),
        enqueuedAt: "2026-11-03T00:00:00Z"
    )
    try await OutboxStore.append(entry: entry, to: storage)
    return entry
}

/// Appends `count` pending entries for distinct rows under `nodeID`.
func appendPendingRows(_ storage: any Storage, count: Int, nodeID: Int32) async throws -> [OutboxEntry] {
    var entries: [OutboxEntry] = []
    for index in 0..<count {
        entries.append(try await appendPending(
            storage,
            rowKey: UUID(),
            nodeID: nodeID,
            physicalTime: seededPhysicalTime + Int64(index)
        ))
    }
    return entries
}

/// Up to 100 pending outbox entries, parked entries excluded; these fixtures seed at most three.
func pendingEntries(_ storage: any Storage) async throws -> [OutboxEntry] {
    try await OutboxStore.readBatch(from: storage, limit: 100)
}

/// The identity row this device has persisted, if any.
func storedIdentity(_ storage: any Storage) async throws -> DeviceIdentity? {
    try await DeviceIdentityStore(storage: storage).load()
}

/// Enables a first engine on `storage`, so the store holds this device's identity
/// and the registry holds its claim, then disables it. Returns the persisted identity.
func claimFirstSlot(_ cloud: CloudZoneFake, storage: any Storage) async throws -> DeviceIdentity {
    let first = await freshEngine(cloud)
    try await enableDetached(first, storage: storage)
    try await first.disable()
    return try #require(try await storedIdentity(storage))
}
