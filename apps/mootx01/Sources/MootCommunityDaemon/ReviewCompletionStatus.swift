// ReviewCompletionStatus.swift
// Completion status of a review session (CORE-05); wire discriminator "state".

/// Current completion status of a review session.
///
/// Discriminator: "state".
public enum ReviewCompletionStatus: Sendable, Equatable {
    /// Session exists but review has not started (no actions applied yet).
    case notStarted
    /// Review is underway (at least one action applied or session retrieved).
    case inProgress
    /// Review is complete; carries the durable receipt.
    case completed(receipt: ReviewCompletionReceipt)
}
