// ExpungeFenceAuthorizer.swift: the outbound authorizer `CloudKitExpungeFenceTests` permits, denies or holds rows with.

import Foundation
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit

/// Permits or denies every outbound row, signals each call, and with `holdFirst` holds the first
/// call until `release()`, so a test can run a commit while that call is in flight.
final class ExpungeFenceAuthorizer: OutboundSyncAuthorizing, @unchecked Sendable {
    private let lock = NSLock()
    private var calls = 0
    private let permits: Bool
    private let holdFirst: Bool
    private let reached: AsyncStream<Void>
    private let reachedSignal: AsyncStream<Void>.Continuation
    private let released: AsyncStream<Void>
    private let releaseSignal: AsyncStream<Void>.Continuation

    init(permits: Bool = true, holdFirst: Bool = false) {
        self.permits = permits
        self.holdFirst = holdFirst
        (reached, reachedSignal) = AsyncStream<Void>.makeStream()
        (released, releaseSignal) = AsyncStream<Void>.makeStream()
    }

    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool {
        let isFirst = countCall() == 1
        reachedSignal.yield()
        if holdFirst, isFirst {
            for await _ in released { break }
        }
        return permits
    }

    /// Returns once one more call has reached the authorizer.
    func waitForCall() async {
        for await _ in reached { break }
    }

    /// Releases the held first call.
    func release() {
        releaseSignal.yield()
        releaseSignal.finish()
    }

    private func countCall() -> Int {
        lock.lock()
        defer { lock.unlock() }
        calls += 1
        return calls
    }
}
