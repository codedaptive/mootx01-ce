// ExpungeFenceAuthorizer.swift: the outbound authorizer the expunge fence tests use as an observer barrier.

import Foundation
import ConvergenceKit
import PersistenceKit

/// Permits every outbound row and signals each call. With `holdFirst`, the first call waits
/// until `open()`, so a test can run a commit while that call is in flight.
final class ExpungeFenceAuthorizer: OutboundSyncAuthorizing, @unchecked Sendable {
    private let lock = NSLock()
    private var calls = 0
    private let holdFirst: Bool
    private let reached: AsyncStream<Void>
    private let reachedSignal: AsyncStream<Void>.Continuation
    private let opened: AsyncStream<Void>
    private let openSignal: AsyncStream<Void>.Continuation

    init(holdFirst: Bool = false) {
        self.holdFirst = holdFirst
        (reached, reachedSignal) = AsyncStream<Void>.makeStream()
        (opened, openSignal) = AsyncStream<Void>.makeStream()
    }

    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool {
        let isFirst = countCall() == 1
        reachedSignal.yield()
        if holdFirst, isFirst {
            for await _ in opened { break }
        }
        return true
    }

    /// Returns once one more call has reached the authorizer.
    func waitForCall() async {
        for await _ in reached { break }
    }

    /// Releases the held first call.
    func open() {
        openSignal.yield()
        openSignal.finish()
    }

    private func countCall() -> Int {
        lock.lock()
        defer { lock.unlock() }
        calls += 1
        return calls
    }
}
