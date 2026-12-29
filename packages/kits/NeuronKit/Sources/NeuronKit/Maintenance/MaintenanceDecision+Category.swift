// MaintenanceDecision+Category.swift
//
// The proposal category `MaintenanceDecision.decide` (MaintenanceDecision.swift) assigns.

import Foundation

extension MaintenanceDecision {
    /// The scan category a decision came from, so the actor can map it to
    /// the right `ProposalKind` and justification. Order of declaration is
    /// the emission order within a cycle.
    public enum Category: String, Sendable, Equatable {
        case auditIntegrity
        case disciplineViolation
        case decay
        case tombstone
        case byReferenceDrift
    }
}
