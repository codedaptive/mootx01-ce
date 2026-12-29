// SSERawReadExecutionContext.swift
//
// Part of the SSE live-tail reader contract (SSETestClient.swift).

// MARK: - Reader contract

/// Which execution context ran the blocking exchange.
enum SSERawReadExecutionContext: Sendable, Equatable {
    /// The synchronous worker ran on the reader's dedicated GCD queue.
    case dispatchWorker
    /// The worker ran anywhere else, such as a Swift cooperative-pool task.
    case other
}
