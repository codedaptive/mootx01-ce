// CKDatabase+CloudKitDatabaseProtocol.swift
//
// CKDatabase's conformance to CloudKitDatabaseProtocol.

import Foundation
import CloudKit
import ConvergenceKit

// MARK: - CKDatabase conformance
//
// CKDatabase (from CloudKit framework) conforming to CloudKitDatabaseProtocol
// (in this module). No @retroactive annotation is needed: @retroactive is required
// only when BOTH the type and the protocol come from external modules. Here the
// protocol is declared in this module, so this is a first-party conformance of an
// external type to our own protocol. CKDatabase is Sendable in the CloudKit
// framework, which satisfies the protocol's Sendable constraint.
//
// Two requirements — modifyRecords(saving:deleting:savePolicy:atomically:) and
// modifyRecordZones(saving:deleting:) — are already present on CKDatabase with
// matching async signatures and are satisfied automatically by the compiler.
//
// Two requirements need explicit implementations:
//   fetch(withRecordIDs:) — bridges from CKDatabase's completion-handler form
//     to the async protocol form via withCheckedThrowingContinuation.
//   fetchZoneChanges(inZoneWith:since:) — bridges from CKDatabase's
//     recordZoneChanges(inZoneWith:since:) and translates the non-constructible
//     CKDatabase.RecordZoneChanges into our CloudKitZoneChanges mirror.

extension CKDatabase: CloudKitDatabaseProtocol {

    /// Bridge from the protocol's async `fetch(withRecordIDs:)` to CKDatabase's
    /// `fetch(withRecordIDs:desiredKeys:completionHandler:)`.
    ///
    /// Fetches all fields (desiredKeys: nil) — the slot registry reads every field.
    /// Uses withCheckedThrowingContinuation because only the callback form of this
    /// API exists on CKDatabase in this SDK version; the structured-concurrency
    /// compiler-generated version is not exposed here.
    public func fetch(
        withRecordIDs recordIDs: [CKRecord.ID]
    ) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] {
        try await withCheckedThrowingContinuation { continuation in
            self.fetch(withRecordIDs: recordIDs, desiredKeys: nil) { result in
                continuation.resume(with: result)
            }
        }
    }

    /// Bridge from CKDatabase.recordZoneChanges(inZoneWith:since:) to CloudKitZoneChanges.
    ///
    /// Conversion is faithful: successful modification results become `modifiedRecords`;
    /// per-record failure entries (throttle or partial CloudKit errors) are dropped —
    /// they remain on the server and arrive on the next pull cycle. All deletions
    /// are forwarded without filtering.
    ///
    /// `changes.moreComing` is forwarded unchanged. Callers that loop
    /// on `moreComing == true` (e.g. `takeZoneSnapshot`) correctly paginate large
    /// zones by passing the returned `changeToken` to the next call.
    public func fetchZoneChanges(
        inZoneWith zoneID: CKRecordZone.ID,
        since token: CKServerChangeToken?
    ) async throws -> CloudKitZoneChanges {
        let changes = try await self.recordZoneChanges(inZoneWith: zoneID, since: token)
        var modifiedRecords: [CKRecord] = []
        for (_, result) in changes.modificationResultsByID {
            if case .success(let mod) = result {
                modifiedRecords.append(mod.record)
            }
        }
        let deletedIDs = changes.deletions.map { $0.recordID }
        return CloudKitZoneChanges(
            modifiedRecords: modifiedRecords,
            deletedRecordIDs: deletedIDs,
            changeToken: changes.changeToken,
            // Thread the real CloudKit moreComing signal through so paginating callers
            // (e.g. takeZoneSnapshot) know when to stop fetching. PullCycle ignores this
            // field (it processes one page per pull cycle and does not loop); snapshot
            // consumers use it to drain the complete zone into a single ZoneSnapshotResult.
            moreComing: changes.moreComing
        )
    }
}
