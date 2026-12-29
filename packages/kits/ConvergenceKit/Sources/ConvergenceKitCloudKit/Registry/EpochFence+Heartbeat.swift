// EpochFence+Heartbeat.swift
//
// EpochFence.heartbeat and the re-enrollment error it throws on a CAS loss.
// Over 150 lines: heartbeat with its doc is 128 lines, and reenrollError, a private helper only heartbeat uses, stays beside it.

import Foundation
import MootProductIdentity
import CloudKit
import ConvergenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitCloudKit.EpochFence")

extension EpochFence {

    /// Verify the epoch fence and heartbeat for this push cycle.
    ///
    /// Fetches this device's slot record from CloudKit, checks that the stored
    /// epoch matches the locally held epoch, then saves an updated last_active_hlc
    /// via a conditional save (compare-and-swap). Must be called at the START of
    /// each push cycle, BEFORE reading the outbox batch.
    ///
    /// - Parameters:
    ///   - identity: This device's current (slot, epoch, deviceUUID) from DeviceIdentityStore.
    ///   - currentHLC: The HLC to stamp as last_active_hlc on the heartbeat save.
    ///   - database: The injectable database seam.
    ///   - zoneID: The manifest's sync zone where the slot record lives.
    ///
    /// - Throws:
    ///   - `SyncError.reenrollRequired(slot:staleEpoch:currentEpoch:)` — the slot's
    ///     epoch on CloudKit has changed (slot was evicted while this device was away),
    ///     OR the conditional save was rejected (extremely rare concurrent eviction).
    ///     The engine must re-claim a fresh slot and re-mint outbox HLCs before pushing.
    ///   - `SyncError.transportFailure(detail:)` — CloudKit fetch or save error.
    public static func heartbeat(
        identity: DeviceIdentity,
        currentHLC: HLC,
        database: any CloudKitDatabaseProtocol,
        zoneID: CKRecordZone.ID
    ) async throws {
        let recordID = SlotRecordMapping.recordID(slot: identity.slot, zoneID: zoneID)

        // Step 1: Fetch this device's slot record.
        let fetchResults: [CKRecord.ID: Result<CKRecord, any Error>]
        do {
            fetchResults = try await database.fetch(withRecordIDs: [recordID])
        } catch {
            throw SyncError.transportFailure(detail: "EpochFence fetch slot \(identity.slot): \(error)")
        }

        // Step 2: Verify the record exists.
        guard let fetchResult = fetchResults[recordID] else {
            // A missing dictionary entry is not CloudKit's unknown-item signal.
            // Fail closed because the server did not acknowledge this record ID.
            throw SyncError.transportFailure(
                detail: "EpochFence fetch slot \(identity.slot): missing per-record result"
            )
        }

        let slotRecord: CKRecord
        switch fetchResult {
        case .success(let r):
            slotRecord = r
        case .failure(let err):
            if isCloudKitError(err, code: .unknownItem) {
                logger.warning("epoch fence: slot \(identity.slot) record absent from registry → reenrollRequired")
                throw SyncError.reenrollRequired(
                    slot: identity.slot,
                    staleEpoch: Int(identity.epoch),
                    currentEpoch: 0
                )
            }
            throw SyncError.transportFailure(detail: "EpochFence fetch slot \(identity.slot): \(err)")
        }

        // Step 3: Read the epoch from the fetched record.
        guard let remoteEpoch = slotRecord["epoch"] as? Int64 else {
            throw SyncError.decodingFailure(
                detail: "EpochFence: slot \(identity.slot) record missing epoch field"
            )
        }

        // Step 3b: Epoch mismatch → this device was evicted while inactive.
        // Throw BEFORE reading any outbox entries: pushing records under the old
        // nodeID would produce HLC collisions whose LWW ties resolve differently
        // on different replicas (silent divergence). Loud failure is correct here.
        if remoteEpoch != identity.epoch {
            logger.warning(
                "epoch fence: slot \(identity.slot) epoch mismatch local=\(identity.epoch) remote=\(remoteEpoch) → reenrollRequired"
            )
            throw SyncError.reenrollRequired(
                slot: identity.slot,
                staleEpoch: Int(identity.epoch),
                currentEpoch: Int(remoteEpoch)
            )
        }

        // Step 4: Update last_active_hlc in place (preserving the change tag)
        // and do a conditional save. This is the heartbeat: it tells other devices
        // this slot is still active so they don't evict it.
        slotRecord["last_active_hlc"] = Int64(bitPattern: currentHLC.packed) as CKRecordValue

        let saveResults: [CKRecord.ID: Result<CKRecord, any Error>]
        do {
            saveResults = try await database.modifyRecords(
                saving: [slotRecord],
                deleting: [],
                savePolicy: .ifServerRecordUnchanged,
                atomically: false
            ).saveResults
        } catch {
            if isServerRecordChanged(error, recordID: recordID) {
                throw reenrollError(
                    identity: identity,
                    remoteEpoch: remoteEpoch,
                    error: error
                )
            }
            throw SyncError.transportFailure(detail: "EpochFence heartbeat save: \(error)")
        }

        guard let saveResult = saveResults[recordID] else {
            throw SyncError.transportFailure(
                detail: "EpochFence heartbeat save: missing result for \(recordID.recordName)"
            )
        }

        switch saveResult {
        case .success:
            logger.debug("epoch fence: heartbeat ok for slot \(identity.slot) epoch \(identity.epoch)")
        case .failure(let error):
            if isServerRecordChanged(error, recordID: recordID) {
                throw reenrollError(
                    identity: identity,
                    remoteEpoch: remoteEpoch,
                    error: error
                )
            }
            throw SyncError.transportFailure(
                detail: "EpochFence heartbeat save \(recordID.recordName): \(error)"
            )
        }
    }

    /// Build the loud re-enrollment error for a heartbeat CAS loss.
    private static func reenrollError(
        identity: DeviceIdentity,
        remoteEpoch: Int64,
        error: any Error
    ) -> SyncError {
        let serverEpoch: Int64
        if let cloudError = error as? CKError,
           let serverRecord = cloudError.serverRecord,
           let epoch = serverRecord["epoch"] as? Int64 {
            serverEpoch = epoch
        } else {
            // A CAS loss means the server record changed after the fetch.
            // Conservatively advance the observed epoch when CloudKit omits it.
            serverEpoch = remoteEpoch + 1
        }
        logger.warning(
            "epoch fence: heartbeat CAS rejected for slot \(identity.slot), serverEpoch=\(serverEpoch) → reenrollRequired"
        )
        return SyncError.reenrollRequired(
            slot: identity.slot,
            staleEpoch: Int(identity.epoch),
            currentEpoch: Int(serverEpoch)
        )
    }
}
