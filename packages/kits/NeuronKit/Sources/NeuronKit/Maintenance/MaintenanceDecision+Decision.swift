// MaintenanceDecision+Decision.swift
//
// One proposal `MaintenanceDecision.decide` (MaintenanceDecision.swift) emits.

import Foundation

extension MaintenanceDecision {
    /// One emit decision: the idempotency `key`, the proposal `target`
    /// RowID, the `category`, and an optional raw `detailValue` — the drift
    /// fraction for the byReference-drift category, `nil` otherwise. The actor
    /// turns each into a `ProposeFrame` with the category's kind and a
    /// justification built from `target` + `detailValue` (audit's
    /// entry-count comes from the actor's in-scope `auditReport`).
    public struct Decision: Sendable, Equatable {
        public let key: String
        public let target: String
        public let category: Category
        public let detailValue: Float?
        public init(key: String, target: String, category: Category, detailValue: Float? = nil) {
            self.key = key
            self.target = target
            self.category = category
            self.detailValue = detailValue
        }
    }
}
