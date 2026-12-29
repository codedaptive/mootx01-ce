import Dispatch
import Synchronization
import Testing
import CorpusKit
@testable import CorpusKitProviders

/// Blocks the calling thread until `semaphore` is signalled; a stand-in for a
/// stuck Core AI call or another holder of a constrained Dispatch thread.
private func hold(_ semaphore: DispatchSemaphore) {
    semaphore.wait()
}

/// What started on the global queue: holders, and the probe submitted after them.
private final class PoolProbe: Sendable {
    let holdersStarted = Atomic<Int>(0)
    let probeStarted = Atomic<Bool>(false)
}

/// `CoreAICallGate`'s real Dispatch timer and timer executor while GCD's
/// constrained thread pool is used up. The global queues run their blocks in
/// order, so blocked holders submitted first take every constrained thread, and
/// a timer that fires through a global queue waits behind them for good. The
/// gate's timer, on its own serial queue, still delivers the overrun. A probe
/// submitted after the holders can start only if a thread was left after every
/// holder took one, so the test fails when it cannot saturate the pool.
@Suite("Core AI call gate, constrained pool used up")
struct CoreAICallGateConstrainedPoolTests {
    @Test("a prediction overrun is delivered while the constrained pool is used up", .timeLimit(.minutes(1)))
    func overrunIsDeliveredWithTheConstrainedPoolUsedUp() async {
        let bounds = CoreAICallBounds(
            run: .milliseconds(200),
            sleep: { try await CoreAICallBounds.dispatchSleep($0) })
        let gate = CoreAICallGate(modelID: "model-pool", bounds: bounds)
        let stuck = DispatchSemaphore(value: 0)
        let holders = 256
        let probe = PoolProbe()
        for _ in 0..<holders {
            DispatchQueue.global().async {
                probe.holdersStarted.add(1, ordering: .sequentiallyConsistent)
                hold(stuck)
            }
        }
        DispatchQueue.global().async { probe.probeStarted.store(true, ordering: .sequentiallyConsistent) }
        let caller = Task { () -> Result<Int, any Error> in
            do {
                return .success(try await gate.run("prediction") { hold(stuck); return 1 })
            } catch {
                return .failure(error)
            }
        }
        // Ends a hang as the caller's CancellationError instead of a time-limit kill.
        let watchdog = DispatchWorkItem { caller.cancel() }
        DispatchQueue(label: "CorpusKit.Tests.ConstrainedPoolWatchdog").asyncAfter(
            deadline: .now() + 20, execute: watchdog)
        let result = await caller.value
        watchdog.cancel()
        let probeStarted = probe.probeStarted.load(ordering: .sequentiallyConsistent)
        let holdersStarted = probe.holdersStarted.load(ordering: .sequentiallyConsistent)
        // Releases every holder and the gate's op, whatever the outcome, before any assertion.
        for _ in 0...holders { stuck.signal() }

        #expect(
            !probeStarted,
            "the constrained pool was not saturated: a global-queue probe started before the overrun (\(holdersStarted) of \(holders) holders started)")
        guard case .failure(let error) = result else {
            Issue.record("expected deadlineExceeded, got a value")
            return
        }
        #expect(
            (error as? EncoderError)
                == .deadlineExceeded("model-pool: prediction did not return within 0.2 seconds"),
            "got \(error)")
        #expect(gate.deadReason == "model-pool: dead since prediction did not return within 0.2 seconds")
    }
}
