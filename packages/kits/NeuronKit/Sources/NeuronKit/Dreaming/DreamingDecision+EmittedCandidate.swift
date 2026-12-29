// DreamingDecision+EmittedCandidate.swift
//
// A candidate `DreamingDecision.decide` (DreamingDecision.swift) cleared.

import Foundation

extension DreamingDecision {
    /// A candidate the gate cleared. ALPHA sends its pair to the dream sink;
    /// THETA turns it into a `ProposeFrame` with confidence in its justification.
    public struct EmittedCandidate: Sendable, Equatable {
        public let key: String
        public let endpointA: String
        public let endpointB: String
        public let attempts: Int
        public let confidence: Float
    }
}
