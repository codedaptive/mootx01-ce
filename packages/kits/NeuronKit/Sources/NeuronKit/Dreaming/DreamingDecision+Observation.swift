// DreamingDecision+Observation.swift
//
// The co-recall window `DreamingDecision.decide` (DreamingDecision.swift) reads.

import Foundation

extension DreamingDecision {
    /// A co-recall window drained from the dreaming queue — the identity-free
    /// projection of a dreaming queue item (no substrate dependency).
    public struct Observation: Sendable, Equatable {
        public let endpointA: String
        public let endpointB: String
        public let attempts: Int
        public let evidenceTargets: [String]
        public init(
            endpointA: String, endpointB: String,
            attempts: Int, evidenceTargets: [String]
        ) {
            self.endpointA = endpointA
            self.endpointB = endpointB
            self.attempts = attempts
            self.evidenceTargets = evidenceTargets
        }
    }
}
