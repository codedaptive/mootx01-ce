// ZonePushProofError.swift
//
// Errors thrown by pushZoneBatch.

import Foundation

// MARK: - ZonePushProofError

/// Errors from the push-proof path.
public enum ZonePushProofError: Error, Sendable {
    /// The protocol's `modifyRecords` result contained a record not in the
    /// submitted batch, or a batch record was missing from the results. Either
    /// indicates a protocol violation (the fake or real database returned
    /// unexpected IDs). The proof is not constructed; the caller must investigate.
    case resultMismatch(detail: String)

    /// The protocol returned a save result for a record whose CKRecord could not
    /// be decoded via `CKRecordMapping.decode`. The returned record is suspect;
    /// the caller should treat this as a corrupt round-trip.
    case decodeFailure(recordName: String, underlying: any Error)
}
