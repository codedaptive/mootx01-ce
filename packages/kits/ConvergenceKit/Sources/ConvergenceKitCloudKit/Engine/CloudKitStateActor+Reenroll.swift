// CloudKitStateActor+Reenroll.swift
//
// `reenroll(zoneID:)`: claims a slot again after EpochFence requires
// re-enrollment, re-mints the outbox and persists the new identity.

import Foundation
import MootProductIdentity
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitCloudKit.Engine")

extension CloudKitStateActor {
    /// Re-enroll after a reenrollRequired event from EpochFence.
    ///
    /// Called by PushCycle when EpochFence throws reenrollRequired. The sequence:
    /// 1. Obtain an authoritative claim via SlotClaimOperation; it may reuse a
    ///    slot already owned by this device UUID, including the same slot.
    /// 2. Re-mint pending outbox row HLCs under the new nodeID, excluding fenced
    ///    entries. This does not recall any delivery whose confirmation failed.
    /// 3. Persist the new identity to DeviceIdentityStore.
    /// 4. Update the actor's HLC generator and currentIdentity.
    ///
    /// After this returns, PushCycle retries the push with the new nodeID.
    func reenroll(zoneID: CKRecordZone.ID) async throws {
        guard let storage, let db = database, let iStore = identityStore,
              let oldIdentity = currentIdentity else {
            throw SyncError.notEnabled
        }

        logger.info("re-enrolling: old slot \(oldIdentity.slot) epoch \(oldIdentity.epoch)")

        // Claim a fresh slot. Pass the old slot as preferred so we reclaim it
        // if available (e.g. the eviction was a false alarm / transient race).
        let claimOp = SlotClaimOperation(
            database: db,
            zoneID: zoneID,
            deviceUUID: oldIdentity.deviceUUID
        )
        let newSlot = try await claimOp.claim(preferring: oldIdentity.slot)
        let newNodeID = Int32(newSlot.slot)

        // Re-mint eligible pending row HLCs under the authoritative claimed nodeID,
        // excluding fenced keys. This refreshes queued row HLCs after supersession;
        // the claim may keep the same numeric nodeID. It neither recalls prior
        // deliveries nor guarantees an HLC newer than every confirmed one.
        try await OutboxStore.remintAll(from: storage, newNodeID: newNodeID, nowMillis: nowMillis())

        // Persist and cache the new identity.
        let newIdentity = DeviceIdentity(
            deviceUUID: newSlot.deviceUUID,
            slot: newSlot.slot,
            epoch: newSlot.epoch,
            claimedAt: newSlot.claimedAt
        )
        try await iStore.save(newIdentity)
        self.currentIdentity = newIdentity
        self.hlcGenerator = HLCGenerator(nodeID: newNodeID)

        logger.info("re-enrolled: new slot \(newSlot.slot) epoch \(newSlot.epoch)")
    }
}
