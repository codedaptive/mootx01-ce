// CloudKitDatabaseProtocol.swift
//
// Minimal protocol seam over the CKDatabase operations used by
// CloudKitStateActor's push, pull, slot-claim, and epoch-fence paths.
// Enables test injection without requiring a live CloudKit container.
//
// WHY A SEAM:
// CKDatabase cannot be constructed or subclassed in tests. Every call site
// that reaches container.privateCloudDatabase directly is opaque to unit
// tests. This protocol makes each operation injectable so tests can script
// slot registry snapshots, CAS outcomes, and zone-change payloads without
// network access or an iCloud account. Engine tests run against scripted
// databases through this seam.
//
// Compare-and-swap support is required for atomic device-slot claims.

import Foundation
import CloudKit
import ConvergenceKit

// MARK: - CloudKitDatabaseProtocol

/// Seam over the CKDatabase operations used by the ConvergenceKit CloudKit engine.
///
/// Production conforming type: `CKDatabase`, through the extension in
/// CKDatabase+CloudKitDatabaseProtocol.swift.
/// Test conforming types: actors or structs that script responses.
/// All methods are `async throws` matching the CloudKit async API.
public protocol CloudKitDatabaseProtocol: Sendable {

    /// Upsert or delete records.
    ///
    /// Used by:
    /// - `PushCycle` with `savePolicy: .changedKeys` — unconditional push
    /// - `SlotClaimOperation` with `savePolicy: .ifServerRecordUnchanged` — CAS claim
    /// - `EpochFence` with `savePolicy: .ifServerRecordUnchanged` — heartbeat CAS
    ///
    /// Returns per-record results. PushCycle classifies them with PushResults.
    func modifyRecords(
        saving recordsToSave: [CKRecord],
        deleting recordIDsToDelete: [CKRecord.ID],
        savePolicy: CKModifyRecordsOperation.RecordSavePolicy,
        atomically: Bool
    ) async throws -> (saveResults: [CKRecord.ID: Result<CKRecord, any Error>],
                       deleteResults: [CKRecord.ID: Result<Void, any Error>])

    /// Fetch individual records by ID.
    ///
    /// Used by:
    /// - `SlotClaimOperation`: fetches all 15 well-known slot record IDs to build
    ///   the current registry snapshot before running a claim decision
    /// - `EpochFence`: fetches this device's own slot record to verify epoch and
    ///   get the change tag for the subsequent conditional heartbeat save
    func fetch(
        withRecordIDs recordIDs: [CKRecord.ID]
    ) async throws -> [CKRecord.ID: Result<CKRecord, any Error>]

    /// Fetch zone changes since a server change token.
    ///
    /// Returns `CloudKitZoneChanges` (constructible mirror) rather than
    /// `CKDatabase.RecordZoneChanges` (non-constructible) so PullCycle tests
    /// can script the response. The `CKDatabase` conformance bridges faithfully.
    func fetchZoneChanges(
        inZoneWith zoneID: CKRecordZone.ID,
        since token: CKServerChangeToken?
    ) async throws -> CloudKitZoneChanges

    /// Modify record zones.
    ///
    /// Used by `CloudKitStateActor.enable()` to create or confirm the sync zone.
    /// Errors are swallowed by the engine when the zone already exists.
    func modifyRecordZones(
        saving recordZonesToSave: [CKRecordZone],
        deleting recordZoneIDsToDelete: [CKRecordZone.ID]
    ) async throws -> (saveResults: [CKRecordZone.ID: Result<CKRecordZone, any Error>],
                       deleteResults: [CKRecordZone.ID: Result<Void, any Error>])

    /// Modify subscriptions.
    ///
    /// Used by `ZoneSubscription` to register and deregister
    /// `CKRecordZoneSubscription`s idempotently. The subscription ID is
    /// derived from the zone name (fixed, deterministic), so saving an
    /// already-existing subscription is a no-op on the CloudKit server.
    func modifySubscriptions(
        saving subscriptionsToSave: [CKSubscription],
        deleting subscriptionIDsToDelete: [CKSubscription.ID]
    ) async throws -> (saveResults: [CKSubscription.ID: Result<CKSubscription, any Error>],
                       deleteResults: [CKSubscription.ID: Result<Void, any Error>])
}
