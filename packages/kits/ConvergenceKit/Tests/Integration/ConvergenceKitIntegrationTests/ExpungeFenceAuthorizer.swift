// ExpungeFenceAuthorizer.swift: the signalling outbound authorizer both expunge fence observer read-error suites use.

import ConvergenceKit
import PersistenceKit

/// Permits every outbound row and signals each call.
final class ExpungeFenceAuthorizer: OutboundSyncAuthorizing, @unchecked Sendable {
    private let reached: AsyncStream<Void>
    private let reachedSignal: AsyncStream<Void>.Continuation

    init() {
        (reached, reachedSignal) = AsyncStream<Void>.makeStream()
    }

    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool {
        reachedSignal.yield()
        return true
    }

    /// Returns once one more call has reached the authorizer.
    func waitForCall() async {
        for await _ in reached { break }
    }
}
