// RetrainingOutcome.swift
//
// The result of one bounded retraining attempt.

public enum RetrainingOutcome: Sendable, Equatable {
    case completed
    case skipped(RetrainingSkipReason)
}
