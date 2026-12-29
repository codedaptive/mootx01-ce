// RetrainingSkipReason.swift
//
// Why a bounded retraining attempt stopped without publishing.

public enum RetrainingSkipReason: Sendable, Equatable {
    case documentLimit(actual: Int, limit: Int)
    case cancelled
    case deadlineExceeded
}
