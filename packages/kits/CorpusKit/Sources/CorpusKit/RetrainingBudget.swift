// RetrainingBudget.swift
//
// The work limits of one full-corpus provider retraining attempt.

import Foundation

/// Work limits applied to one full-corpus provider retraining attempt.
public struct RetrainingBudget: Sendable {
    public let maxDocuments: Int
    public let maxSweeps: Int
    public let deadline: ContinuousClock.Instant?

    public init(maxDocuments: Int, maxSweeps: Int, deadline: ContinuousClock.Instant? = nil) {
        self.maxDocuments = max(1, maxDocuments)
        self.maxSweeps = max(1, maxSweeps)
        self.deadline = deadline
    }

    public static let unbounded = RetrainingBudget(
        maxDocuments: .max, maxSweeps: .max, deadline: nil)

    public var cancellationReason: RetrainingSkipReason? {
        if Task<Never, Never>.isCancelled { return .cancelled }
        if let deadline, ContinuousClock.now >= deadline { return .deadlineExceeded }
        return nil
    }
}
