import Testing
import ConvergenceKit
@testable import ConvergenceKitCloudKit

@Suite struct AdaptivePollSchedulerStopAndWaitTests {
    @Test func stopAndWaitIncludesInFlightPull() async throws {
        let held = HeldSchedulerPull()
        let scheduler = AdaptivePollScheduler(
            pull: { await held.pull(); return .empty },
            sleep: { _ in },
            nowMs: { 0 }
        )
        await scheduler.start()
        await held.waitUntilReached()
        let stopper = Task {
            await scheduler.stopAndWait()
            await held.stopped()
        }
        // Bounded by a yield count, so a stop that never clears the loop fails instead of hanging.
        var cleared = await scheduler._loopTask == nil
        for _ in 0..<100_000 where !cleared {
            await Task.yield()
            cleared = await scheduler._loopTask == nil
        }
        try #require(cleared)
        for _ in 0..<1_000 { await Task.yield() }
        #expect(await held.events.isEmpty)
        await held.release()
        await stopper.value
        #expect(await held.events == ["pull returned", "stopAndWait returned"])
    }
}
