import Foundation
import Synchronization
@testable import CorpusKit

#if DEBUG
final class ClaimWindowLatch: Sendable {
    private let state = Mutex((armed: false, fired: false))
    private let site: DrainClaimSite
    private let gate: DrainClaimGateStandIn
    private let trackWorker: Bool
    private let observe: (@Sendable () -> Bool)?
    private let observation = Mutex<Bool?>(nil)
    private let events: AsyncStream<Int>
    private let continuation: AsyncStream<Int>.Continuation

    init(site: DrainClaimSite, gate: DrainClaimGateStandIn, trackWorker: Bool = true,
         observe: (@Sendable () -> Bool)? = nil) {
        self.site = site
        self.gate = gate
        self.trackWorker = trackWorker
        self.observe = observe
        let (events, continuation) = AsyncStream<Int>.makeStream()
        self.events = events
        self.continuation = continuation
    }

    var observed: Bool? { observation.withLock { $0 } }

    func arm() { state.withLock { $0.armed = true } }

    func close(at site: DrainClaimSite) async {
        guard site == self.site, state.withLock({ state in
            guard state.armed && !state.fired else { return false }
            state.fired = true
            return true
        }) else { return }
        if let observe { observation.withLock { $0 = observe() } }
        if trackWorker { gate.identifyCurrentWorker() }
        let asks = trackWorker ? await gate.closeForWorker() : await gate.close()
        continuation.yield(asks)
    }

    func wait() async -> Int? {
        var iterator = events.makeAsyncIterator()
        return await iterator.next()
    }
}
#endif
