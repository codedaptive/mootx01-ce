import Foundation

// MARK: - ReviewSessionCompletionStatus

/// CONTRACT-04: Daemon-reported completion state of a session.
public enum ReviewSessionCompletionStatus: Sendable, Equatable {
    /// Started but not yet completed.
    case inProgress
    /// Successfully completed; the receipt is the canonical record.
    case completed(receipt: ReviewCompletionReceipt)
    /// Not yet started (e.g. fresh session that was just loaded).
    case notStarted
}
