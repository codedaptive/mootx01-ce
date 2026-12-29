// SSEDeadlineFailure.swift
//
// Part of the SSE live-tail reader contract (SSETestClient.swift).

/// Deadline observations made on the reader's monotonic clock.
struct SSEDeadlineFailure: Error, Sendable {
    let start: UInt64
    let initialDeadline: UInt64
    let deadlineAtThrow: UInt64
    let thrownAt: UInt64
}
