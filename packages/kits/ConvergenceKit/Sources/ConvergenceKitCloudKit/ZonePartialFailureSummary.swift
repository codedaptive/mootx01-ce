// ZonePartialFailureSummary.swift
//
// The partial-failure counts carried by a ZonePushProof.

import Foundation

// MARK: - ZonePartialFailureSummary

/// Summary of partial failures in a push batch.
///
/// Present in `ZonePushProof.partialFailureSummary` when at least one record
/// failed. The proof never claims batch success when this is non-nil.
public struct ZonePartialFailureSummary: Sendable {
    /// Number of records in the save batch that failed.
    public let failedSaveCount: Int
    /// Number of record IDs in the delete batch that failed.
    public let failedDeleteCount: Int

    public init(failedSaveCount: Int, failedDeleteCount: Int) {
        self.failedSaveCount = failedSaveCount
        self.failedDeleteCount = failedDeleteCount
    }
}
