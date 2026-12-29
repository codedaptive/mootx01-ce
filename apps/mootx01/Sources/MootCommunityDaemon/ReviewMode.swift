// ReviewMode.swift
// Per-kind dashboard status (CORE-05); wire discriminator "status".

import Foundation

/// Per-kind status for the dashboard response.
///
/// Discriminator: "status" (contract spec ReviewMode.discriminator).
/// Common field: "kind" (ReviewKind) — present on every variant.
public enum ReviewMode: Sendable, Equatable {
    /// The review is available but not yet due.
    case available(kind: ReviewKind)
    /// The review is due (should be performed soon).
    case due(kind: ReviewKind)
    /// A session is in progress; carries the session UUID.
    case inProgress(kind: ReviewKind, sessionID: UUID)
    /// The review was completed; carries the completion receipt.
    case completed(kind: ReviewKind, receipt: ReviewCompletionReceipt)
    /// Generation is blocked by a reason code.
    case blocked(kind: ReviewKind, reason: String)

    /// The review kind for this mode entry.
    var kind: ReviewKind {
        switch self {
        case .available(let k): return k
        case .due(let k): return k
        case .inProgress(let k, _): return k
        case .completed(let k, _): return k
        case .blocked(let k, _): return k
        }
    }
}
