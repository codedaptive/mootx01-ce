// This integration test waits on a real clock: a 20 ms sleep and a 5 s poll.

import Testing
import Foundation
import AriaMCP
import ServingLib

@Suite("HTTP transport gate starvation", .serialized)
struct HTTPTransportGateStarvationTests {
    // MARK: - Async gate does not starve the cooperative pool

    /// A DispatchSemaphore-backed gate would BLOCK a cooperative-pool thread for
    /// each of K queued Tasks calling waitForSlot(). When K approached the pool
    /// thread count (≈ CPU count), no threads would remain available to resume
    /// off-pool read continuations held by active connections, stalling the
    /// loopback HTTP endpoint indefinitely.
    ///
    /// Queued Tasks SUSPEND at waitForSlot() (freeing their cooperative-pool
    /// threads), so the pool is never exhausted. This test demonstrates that
    /// K >> cooperative-pool-thread-count queued waiters drain correctly without
    /// deadlock. A blocking implementation would stall this test (all pool
    /// threads parked on semaphore.wait()).
    ///
    /// Shape: gate(maxConcurrent=2, maxQueued=20). Acquire 2 slots, enqueue 20
    /// more via tryEnqueue; spawn a Task per queued slot that awaits waitForSlot()
    /// and then releases. Release the 2 held slots; all 20 Tasks should drain.
    @Test("Gate starvation regression (105e5a96): async waiters drain without deadlock")
    func gateStarvationRegressionAsyncWaitersNeverDeadlock() async throws {
        let maxConcurrent = 2
        let queued = 20   // well above a typical cooperative-pool thread count
        let gate = ConcurrencyGate(maxConcurrent: maxConcurrent, maxQueued: queued)

        // Acquire all maxConcurrent slots (non-blocking: slots are available).
        for _ in 0..<maxConcurrent {
            #expect(gate.tryEnqueue() == true, "initial slot enqueue must succeed")
        }
        // Simulate that the active slots are held by off-pool reads (like real serve()),
        // so we call tryEnqueue for the active slots without waitForSlot — the semaphore
        // holds maxConcurrent tokens. Acquire them here to drain the token pool.
        for _ in 0..<maxConcurrent { await gate.waitForSlot() }

        // Enqueue `queued` additional waiters. Each Task SUSPENDS at waitForSlot()
        // rather than blocking a cooperative-executor thread.
        // With DispatchSemaphore.wait() these Tasks would each occupy a
        // thread, exhausting the pool and preventing the release() defers from running.
        // DrainState is a @unchecked Sendable reference type — the same pattern as
        // SatShared in the E2E saturation test in
        // Tests/Integration/AriaMCPIntegrationTests/HTTPTransportSaturationTests.swift. NSLock protects the counter.
        final class DrainState: @unchecked Sendable {
            private let lock = NSLock()
            private var _count = 0
            func increment() { lock.withLock { _count += 1 } }
            var count: Int { lock.withLock { _count } }
        }
        let state = DrainState()

        for _ in 0..<queued {
            #expect(gate.tryEnqueue() == true, "soft-queue enqueue must succeed")
            Task {
                await gate.waitForSlot()   // suspends until signalled (not blocks)
                state.increment()
                gate.release()             // pass the slot forward
            }
        }

        // Brief sleep so all Tasks reach waitForSlot() and suspend before we release.
        try await Task.sleep(nanoseconds: 20_000_000)   // 20 ms

        // Release the 2 held concurrent slots. Each release() signals one waiter;
        // that waiter's release() signals the next — chain-draining all 20.
        for _ in 0..<maxConcurrent { gate.release() }

        // Poll until all 20 waiters have drained (bounded: 5 s).
        let deadline = ContinuousClock.now + .seconds(5)
        while state.count < queued && ContinuousClock.now < deadline {
            try await Task.sleep(nanoseconds: 5_000_000)   // 5 ms
        }

        #expect(state.count == queued, "all \(queued) queued waiters must drain without deadlock")
        // Depth accounting: tryEnqueue was called (maxConcurrent + queued) = 22 times.
        // Releases: 2 (our explicit releases before the poll loop, which triggered the
        // chain) + 20 (each waiter task called gate.release() once) = 22 total.
        // Final activeCount = 22 − 22 = 0.
        for _ in 0..<5 { await Task.yield() }
        #expect(gate.currentDepth == 0, "gate must be empty after all slots released")
    }

}
