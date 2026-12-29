// MaintenanceDecision+DriftRow.swift
//
// A drift scan input of `MaintenanceDecision.decide` (MaintenanceDecision.swift).

import Foundation

extension MaintenanceDecision {
    /// A scope/reference key paired with a drift fraction in `[0, 1]`, the
    /// input to the byReference-validity scan.
    public struct DriftRow: Sendable, Equatable {
        public let key: String
        public let driftFraction: Float
        public init(key: String, driftFraction: Float) {
            self.key = key
            self.driftFraction = driftFraction
        }
    }
}
