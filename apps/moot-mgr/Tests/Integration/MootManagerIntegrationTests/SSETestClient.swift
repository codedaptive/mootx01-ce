// SSETestClient.swift
//
// Test-only support for the SSE live-tail gates (GET /api/events?stream=1).
//
// readSSEFrame is the raw-socket reader used by the live-tail test.
//
// WHY A DEDICATED QUEUE AND A KEY: blocking socket syscalls must not run on
// Swift's cooperative pool (see LoopbackHTTPTestClient.swift for the starvation
// this causes under parallel tests). The context proof asks the running queue
// for a key that is set only on the reader's own queue, so the gate records
// where the worker actually ran instead of trusting a result constant.

import Dispatch
import Foundation

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

// MARK: - Reader

/// Reads one SSE response from `GET /api/events?stream=1` on 127.0.0.1:`port`.
///
/// Suspends the caller while a dedicated GCD worker connects, sends, and reads.
/// One monotonic budget covers connect and all I/O; it starts when the worker
/// starts, so time spent waiting for the queue is not charged to the reader.
/// Only a complete data frame succeeds. The response is capped at 64 KiB to
/// bound a peer that never frames.
func readSSEFrame(port: UInt16, timeoutMilliseconds: Int = 2000) async throws -> SSERawReadResult {
    let queue = DispatchQueue(label: "moot-mgr.tests.sse-reader", qos: .userInitiated)
    queue.setSpecific(key: sseReaderQueueKey, value: SSEReaderQueueMarker())
    return try await withCheckedThrowingContinuation { continuation in
        queue.async {
            // The synchronous exchange closes its descriptor before resuming once.
            let result = Result {
                let (start, deadline) = try sseDeadline(milliseconds: timeoutMilliseconds)
                do {
                    return try sseSocketExchange(port: port, deadline: deadline)
                } catch SSERawReadError.deadlineExceeded(let effectiveDeadline, let thrownAt) {
                    throw SSEDeadlineFailure(start: start, initialDeadline: deadline,
                                             deadlineAtThrow: effectiveDeadline, thrownAt: thrownAt)
                }
            }
            continuation.resume(with: result)
        }
    }
}

/// Makes a checked monotonic deadline without narrowing or overflowing input.
private func sseDeadline(milliseconds: Int) throws -> (start: UInt64, deadline: UInt64) {
    guard milliseconds > 0, let value = UInt64(exactly: milliseconds) else {
        throw SSERawReadError.invalidDeadlineBudget
    }
    let (nanoseconds, multiplied) = value.multipliedReportingOverflow(by: 1_000_000)
    let start = DispatchTime.now().uptimeNanoseconds
    let (deadline, added) = start.addingReportingOverflow(nanoseconds)
    guard !multiplied, !added else { throw SSERawReadError.invalidDeadlineBudget }
    return (start, deadline)
}
