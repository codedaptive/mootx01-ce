// MaintenanceDecision+Outcome.swift
//
// The cycle's decisions from `MaintenanceDecision.decide` (MaintenanceDecision+Decide.swift).

import Foundation

extension MaintenanceDecision {
    /// The cycle's decisions. `emitted` is in scan order (audit, forbidden,
    /// decay, tombstone, byReference); the `*Candidates` and
    /// `byReferenceDrifts` counts are crossers (counted whether or not the
    /// B-4 dedup suppressed them — matching the daemon's report semantics).
    public struct Outcome: Sendable, Equatable {
        public let emitted: [Decision]
        public let suppressedDuplicates: Int
        public let decayCandidates: Int
        public let tombstoneCandidates: Int
        public let byReferenceDrifts: Int
        public let updatedProposedKeys: Set<String>
    }
}
