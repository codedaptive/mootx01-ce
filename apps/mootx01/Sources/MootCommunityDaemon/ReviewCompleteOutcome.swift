// ReviewCompleteOutcome.swift
// Result of moot_community_review_complete (CORE-05); wire discriminator "outcome".

/// Result of moot_community_review_complete.
public enum ReviewCompleteOutcome: Sendable {
    /// Session was completed; carries the durable receipt.
    case completed(receipt: ReviewCompletionReceipt)
    /// Completion was refused (session not found, already completed, etc.).
    case refused(reason: String)
    /// An unexpected internal failure prevented completion.
    case failed(reason: String)
}
