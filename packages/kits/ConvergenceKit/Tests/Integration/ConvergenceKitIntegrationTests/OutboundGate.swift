import ConvergenceKit
import PersistenceKit

/// An outbound authorizer that signals each call's arrival and holds the latest call until released.
actor OutboundGate: OutboundSyncAuthorizing {
    private let reached: AsyncStream<Void>
    private let reachedSignal: AsyncStream<Void>.Continuation
    private var releaseContinuation: CheckedContinuation<Void, Never>?
    /// Calls that have arrived so far, each counted once it is held and `release()` can free it.
    private(set) var arrivalCount = 0

    init() {
        (reached, reachedSignal) = AsyncStream<Void>.makeStream()
    }

    func permitsOutbound(table: String, values: [String: TypedValue]) async throws -> Bool {
        await withCheckedContinuation { continuation in
            releaseContinuation = continuation
            arrivalCount += 1
            reachedSignal.yield()
        }
        return true
    }

    func waitUntilReached() async {
        for await _ in reached { break }
    }

    func release() {
        releaseContinuation?.resume()
        releaseContinuation = nil
    }
}
