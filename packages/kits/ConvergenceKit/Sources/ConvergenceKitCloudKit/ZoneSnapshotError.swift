// ZoneSnapshotError.swift
//
// Errors thrown by takeZoneSnapshot.

import Foundation

// MARK: - ZoneSnapshotError

/// Errors from the zone snapshot path.
public enum ZoneSnapshotError: Error, Sendable {
    /// A modified record from `fetchZoneChanges` could not be decoded via
    /// `CKRecordMapping.decode`. The snapshot does not proceed; the caller
    /// should treat this as a protocol violation (wrong representation, corrupt
    /// record, or mismatched manifest).
    case decodeFailure(recordName: String, underlying: any Error)
}
