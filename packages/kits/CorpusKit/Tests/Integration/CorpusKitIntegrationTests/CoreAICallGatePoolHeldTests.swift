import Dispatch
import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders

extension PoolHeldSuites {
@Suite struct CoreAICallGatePoolHeldTests {
    // An actor on its own serial queue calls the gate while the pool is held: the call's result still resumes it
    // (`gateResumesWhileHeld`).
    @Test func runResumesActorWhilePoolIsHeld() async {
        await #expect(processExitsWith: .success) {
            exit(await gateResumesWhileHeld(lookup: false) ? EXIT_SUCCESS : EXIT_FAILURE)
        }
    }

    @Test func lookupResumesActorWhilePoolIsHeld() async {
        await #expect(processExitsWith: .success) {
            exit(await gateResumesWhileHeld(lookup: true) ? EXIT_SUCCESS : EXIT_FAILURE)
        }
    }

    /// With the cooperative pool held, the gate's production Dispatch timer on
    /// CoreAITimerExecutor fires. `PoolHold.fire` then releases the holders, before the sleep
    /// returns; only after that does the caller (a pool task) resume, so run marks the model
    /// dead and throws deadlineExceeded after the release, not during the hold.
    /// The sleep closure first blocks on the timer queue, not the pool, until every holder has
    /// entered and the probe is submitted, or 30 seconds pass; the 200 ms run bound starts only
    /// after that. At fire time the child fails unless the holders were all still held and
    /// the probe had not started. The exit-test child confines a hang to the child process.
    @Test func boundFiresWhileCooperativePoolIsHeld() async {
        await #expect(processExitsWith: .success) {
            let count = ProcessInfo.processInfo.activeProcessorCount
            let hold = PoolHold(count: count)
            let (armed, armSignal) = AsyncStream<Void>.makeStream()
            let bounds = CoreAICallBounds(
                run: .milliseconds(200),
                sleep: { duration in
                    armSignal.yield(())
                    hold.waitUntilHeld()
                    try await CoreAICallBounds.dispatchSleep(duration)
                    hold.fire()
                })
            let gate = CoreAICallGate(modelID: "model-pool", bounds: bounds)
            let stuck = DispatchSemaphore(value: 0)
            let caller = Task { () -> Result<Int, any Error> in
                do {
                    // The inner synchronous closure: DispatchSemaphore.wait is unavailable in an async op.
                    return .success(try await gate.run("prediction") { { stuck.wait() }(); return 1 })
                } catch {
                    return .failure(error)
                }
            }
            var arms = armed.makeAsyncIterator()
            _ = await arms.next()
            Thread.detachNewThread {
                _ = DispatchSemaphore(value: 0).wait(timeout: .now() + 30)
                hold.release()
            }
            for _ in 0..<count { Task.detached { hold.hold() } }
            hold.submitProbe()
            let result = await caller.value
            hold.release()
            stuck.signal()
            guard case .failure(let error) = result,
                  (error as? EncoderError) == .deadlineExceeded("model-pool: prediction did not return within 0.2 seconds"),
                  gate.deadReason == "model-pool: dead since prediction did not return within 0.2 seconds",
                  hold.firedWhileHeld else { exit(EXIT_FAILURE) }
            exit(EXIT_SUCCESS)
        }
    }
}
}
