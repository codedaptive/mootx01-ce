// ExternalModelResourceEstimate.swift
//
// The estimate one loaded native model instance registers in the process
// runtime's external allocation ledger.

import Foundation

/// A conservative estimate for one loaded native model instance.
///
/// This is based on installed file bytes and is not an observed RSS sample.
public struct ExternalModelResourceEstimate: Sendable, Equatable {
    public let id: String
    public let ownerID: String
    public let estimatedPeakBytes: Int64

    public init(id: String, ownerID: String, estimatedPeakBytes: Int64) {
        self.id = id
        self.ownerID = ownerID
        self.estimatedPeakBytes = estimatedPeakBytes
    }
}
