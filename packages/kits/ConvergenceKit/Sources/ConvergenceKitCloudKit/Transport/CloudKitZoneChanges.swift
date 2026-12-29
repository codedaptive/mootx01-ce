// CloudKitZoneChanges.swift
//
// The constructible zone-changes page returned by CloudKitDatabaseProtocol.fetchZoneChanges.

import Foundation
import CloudKit
import ConvergenceKit

// MARK: - CloudKitZoneChanges
//
// Mirror of CKDatabase.RecordZoneChanges that can be constructed in tests.
// CKDatabase.RecordZoneChanges has no public initializer; tests cannot build one
// without a live CloudKit container. CloudKitZoneChanges is our constructible
// mirror. PullCycle uses this type as the result of fetchZoneChanges(inZoneWith:since:).

/// Constructible mirror of CKDatabase.RecordZoneChanges.
///
/// PullCycle receives this from `CloudKitDatabaseProtocol.fetchZoneChanges` rather
/// than from `CKDatabase.recordZoneChanges` directly. This lets test fakes script
/// pull-cycle responses without a live container.
///
/// PAGINATION: when `moreComing` is `true`, call `fetchZoneChanges` again with the
/// returned `changeToken` to get the next page. It defaults to `false`, so existing
/// constructors compile unchanged and produce a final-page result.
public struct CloudKitZoneChanges: Sendable {

    /// Records modified or inserted on the server since the last change token.
    public let modifiedRecords: [CKRecord]

    /// IDs of records deleted on the server since the last change token.
    /// These carry no record type. PullCycle routes them through its fan-out
    /// path, which handles external deletions only.
    ///
    /// Note: `deletedRecordIDs` carries NO HLC. CloudKit gives no per-deletion
    /// timestamp on the `recordZoneChanges` path. Snapshot consumers (for example
    /// `takeZoneSnapshot`) drop deleted entries from the live inventory but cannot
    /// count them in the HLC floor computation.
    public let deletedRecordIDs: [CKRecord.ID]

    /// New server change token to persist after this batch applies.
    /// Nil on a fresh pull (no prior token → zone history start).
    public let changeToken: CKServerChangeToken?

    /// True when more pages remain after this batch. Callers loop until it is
    /// `false`, which paginates a large zone without missing records. The `CKDatabase`
    /// conformance passes the real CloudKit signal through. Test fakes that simulate
    /// a multi-page zone set it `true` on every page but the last.
    public let moreComing: Bool

    public init(
        modifiedRecords: [CKRecord],
        deletedRecordIDs: [CKRecord.ID],
        changeToken: CKServerChangeToken?,
        moreComing: Bool = false
    ) {
        self.modifiedRecords = modifiedRecords
        self.deletedRecordIDs = deletedRecordIDs
        self.changeToken = changeToken
        self.moreComing = moreComing
    }
}
