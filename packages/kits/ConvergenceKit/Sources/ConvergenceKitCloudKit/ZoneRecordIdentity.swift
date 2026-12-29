// ZoneRecordIdentity.swift
//
// The typed identity of one record in a ZoneSnapshotResult inventory.

import Foundation

// MARK: - ZoneRecordIdentity

/// Typed identity of a single CloudKit record: the record type plus the
/// record name (a UUID string). Unique within a zone (CloudKit guarantees
/// recordName uniqueness per zone). Hashable so the full inventory is a Set.
public struct ZoneRecordIdentity: Hashable, Sendable {
    /// CKRecord.recordType — the table identity (kitID + "_" + tableName).
    public let recordType: String
    /// CKRecord.ID.recordName — the row UUID string.
    public let recordName: String

    public init(recordType: String, recordName: String) {
        self.recordType = recordType
        self.recordName = recordName
    }
}
