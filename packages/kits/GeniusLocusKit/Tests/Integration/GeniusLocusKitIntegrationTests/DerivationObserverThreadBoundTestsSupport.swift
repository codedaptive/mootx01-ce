import Foundation
import Testing
@testable import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory

// Shared setup for the DerivationObserverThreadBoundTests suite: the per-half stream counts, the
// live-subscription set, the failure sink and the access fault. The subscription-counting storage and
// observer are in DerivationObserverThreadBoundTestsSupport+CountingStorage.swift.

extension DerivationObserverThreadBoundTests {
    /// Observer streams in each half: iterated-and-cancelled, and never-iterated-and-dropped.
    static let streamsPerHalf = 100
    /// Base subscriptions one observe on a derived table opens: the table's changes and the drawers' sources.
    static let baseSubscriptionsPerStream = 2
}

/// Base subscriptions the counting wrapper has handed out and not yet released, by id. A set, so a
/// release that ran twice cannot drive the count below its true value.
final class LiveSubscriptionSet: @unchecked Sendable {
    private let lock = NSLock()
    private var ids: Set<UUID> = []

    func open(_ id: UUID) {
        lock.lock(); defer { lock.unlock() }
        _ = ids.insert(id)
    }

    func close(_ id: UUID) {
        lock.lock(); defer { lock.unlock() }
        _ = ids.remove(id)
    }

    var count: Int {
        lock.lock(); defer { lock.unlock() }
        return ids.count
    }
}

/// Failures the observer reports, in report order, kept for counting and also yielded to `failures` as
/// they arrive so the test can wait for them. The reporter is synchronous and runs on the observer's
/// task, so it is lock-protected and never awaits.
final class ThreadBoundFailureSink: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [DerivationSyncFailure] = []
    private let arrivals: AsyncStream<DerivationSyncFailure>.Continuation
    /// Every recorded failure, in report order.
    let failures: AsyncStream<DerivationSyncFailure>

    init() {
        (failures, arrivals) = AsyncStream.makeStream()
    }

    func record(_ failure: DerivationSyncFailure) {
        lock.lock(); defer { lock.unlock() }
        recorded.append(failure)
        arrivals.yield(failure)
    }

    /// Lookup failures for `sourceID` at `attempt`.
    func lookupFailures(sourceID: String, attempt: Int) -> Int {
        lock.lock(); defer { lock.unlock() }
        return recorded.reduce(0) { total, failure in
            guard case .retractionLookupFailed(_, let id, let n, _) = failure, id == sourceID, n == attempt else {
                return total
            }
            return total + 1
        }
    }

    /// Retraction-lookup failures recorded after the last `.retractionAbandoned`; all of them when none
    /// is recorded. A stream reports no lookup failure once it has ended, and each stream's failures
    /// precede its own abandonment, so after every stream has ended this is 0.
    func lookupFailuresAfterLastAbandonment() -> Int {
        lock.lock(); defer { lock.unlock() }
        let tail = recorded.reversed().prefix { failure in
            if case .retractionAbandoned = failure { return false }
            return true
        }
        return tail.reduce(0) { total, failure in
            if case .retractionLookupFailed = failure { return total + 1 }
            return total
        }
    }

    /// Abandoned retractions as (table, sourceID, attempts), in report order.
    func abandonments() -> [(table: String, sourceID: String, attempts: Int)] {
        lock.lock(); defer { lock.unlock() }
        return recorded.compactMap { failure in
            guard case .retractionAbandoned(let table, let sourceID, let attempts) = failure else { return nil }
            return (table, sourceID, attempts)
        }
    }
}

enum ThreadBoundAccessFault: Error, CustomStringConvertible {
    case unavailable
    var description: String { "source access unavailable" }
}
