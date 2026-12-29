// ObservationStatus.swift
//
// QUEUEKIT_SPEC I-7 (terminal statuses); shape in QUEUEKIT_INTERFACE § 2.
// Owned by QueueKit. Raw string values match the signal file `status` field
// exactly (QUEUEKIT_INTERFACE § 2 `SignalFile`).

import Foundation

public enum ObservationStatus: String, Sendable, Codable {
    case running          = "running"
    case done             = "done"
    case doneWithConcerns = "done_with_concerns"
    case needsContext     = "needs_context"
    case blocked          = "blocked"

    public var isTerminal: Bool {
        switch self {
        case .running: return false
        case .done, .doneWithConcerns, .needsContext, .blocked: return true
        }
    }
}
