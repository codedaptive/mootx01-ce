// DreamingDecision+Outcome.swift
//
// The cycle's decisions from `DreamingDecision.decide` (DreamingDecision.swift).

import Foundation

extension DreamingDecision {
    /// The cycle's decisions. `updatedConsolidated` folds the EWC++ value
    /// for every observation considered (not just the emitted ones) so the
    /// actor can replace its consolidation map wholesale.
    public struct Outcome: Sendable, Equatable {
        public let emitted: [EmittedCandidate]
        public let suppressedDuplicates: Int
        public let belowThreshold: Int
        public let scores: [String: Float]
        public let updatedConsolidated: [String: Float]
    }
}
