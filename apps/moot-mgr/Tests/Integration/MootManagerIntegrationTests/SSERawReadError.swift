// SSERawReadError.swift
//
// Part of the SSE live-tail reader contract (SSETestClient.swift).

/// Why a read did not return a result.
enum SSERawReadError: Error, Sendable, Equatable {
    /// The loopback connection could not be made.
    case connectFailed
    /// The total budget ran out before the read finished.
    case deadlineExceeded(deadline: UInt64, thrownAt: UInt64)
    /// The requested budget cannot form a monotonic deadline.
    case invalidDeadlineBudget
    /// The peer closed the connection before the read finished.
    case peerClosedBeforeFrame
    /// A socket call failed for a reason the cases above do not name.
    case socketFailed
}
