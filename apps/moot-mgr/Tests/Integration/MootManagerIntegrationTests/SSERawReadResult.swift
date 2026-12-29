// SSERawReadResult.swift
//
// Part of the SSE live-tail reader contract (SSETestClient.swift).

/// The text of a read and the context its worker ran in.
struct SSERawReadResult: Sendable, Equatable {
    let text: String
    let executionContext: SSERawReadExecutionContext
}
