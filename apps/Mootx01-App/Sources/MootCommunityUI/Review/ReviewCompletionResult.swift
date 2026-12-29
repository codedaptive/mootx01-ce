import Foundation

// MARK: - ReviewCompletionResult

/// The result of completing a session via the port.
public enum ReviewCompletionResult: Sendable, Equatable {
    /// Completion was recorded; the receipt is the daemon's canonical record.
    case completed(receipt: ReviewCompletionReceipt)
    /// Completion failed.
    case failed(String)
}
