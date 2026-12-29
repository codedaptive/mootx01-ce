// MaintenanceDecision+AgedRow.swift
//
// An aged-row scan input of `MaintenanceDecision.decide` (MaintenanceDecision.swift).

import Foundation

extension MaintenanceDecision {
    /// An id paired with an age in seconds, the input to the decay and tombstone threshold scans.
    public struct AgedRow: Sendable, Equatable {
        public let id: String
        public let ageSeconds: Double
        public init(id: String, ageSeconds: Double) {
            self.id = id
            self.ageSeconds = ageSeconds
        }
    }
}
