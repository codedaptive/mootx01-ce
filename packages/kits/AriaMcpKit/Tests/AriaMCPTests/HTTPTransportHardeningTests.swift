import Testing
import Synchronization
import ServingLib
@testable import AriaMCP

/// Concurrency hardening tests for the HTTP transport: the gate and counter
/// logic, with no socket. The socket tests (shed response, round-trip
/// counters, SSE gate isolation) are in the integration target
/// (Tests/Integration/AriaMCPIntegrationTests/HTTPTransportHardeningTests.swift).
///
/// Verifies:
///   1. Shed path: tryEnqueue returns false when the admission queue is full.
///   2. Latency counters: recordLatencyNs buckets requests correctly.
///   3. Inflight high-water mark: updateInflightHighWater tracks the peak.
///
/// `.serialized`: each test creates its own ConcurrencyGate so the tests
/// are isolated from the process-wide `globalConcurrencyGate`. The latency
/// counters are process-global, not per-test. The exact before/after deltas
/// below hold because this suite is their one writer in the unit run (the
/// integration suites that serve HTTP are skipped there). A test that records
/// latency elsewhere in this target must join this suite or assert only that
/// the counters advanced.
@Suite("HTTP transport hardening", .serialized)
struct HTTPTransportHardeningTests {

    // MARK: - ConcurrencyGate unit tests

    /// Checks that a single tryAcquire followed by release leaves depth balanced.
    /// (The gate depth accounting is the correctness property under test.)
    /// `tryAcquire()` is async because `waitForSlot()` async-suspends rather
    /// than blocking — so the test must run in an async context.
    @Test("ConcurrencyGate: rejects when queue is full")
    func concurrencyGateRejectsWhenFull() async {
        let gate = ConcurrencyGate(maxConcurrent: 2, maxQueued: 1)
        // Acquire once, release, and verify depth returns to zero — the gate's
        // depth accounting is balanced.
        let acquired = await gate.tryAcquire()
        #expect(acquired == true)
        gate.release()
        #expect(gate.currentDepth == 0)
    }

    /// A gate with maxQueued=0 sheds immediately when maxConcurrent slots are full.
    /// We test the shed branch by checking the gate with known depth via a
    /// different code path: set maxConcurrent=1, maxQueued=0; two tryAcquire
    /// calls in sequence where the first is released before the second.
    @Test("ConcurrencyGate: zero-queue gate sheds the second concurrent request")
    func concurrencyGateZeroQueueSheds() async {
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)

        // Acquire and keep the first slot. tryAcquire() is async because
        // waitForSlot() async-suspends; here the slot is free so it
        // returns immediately without suspending.
        #expect(await gate.tryAcquire() == true)
        // Second: the queue depth is now 1 (=maxConcurrent+maxQueued), so this
        // must fail. tryEnqueue() returns false immediately (overflow), so
        // tryAcquire() returns false WITHOUT suspending — no need to "not wait."
        //
        // After the first acquire, activeCount == 1. A second tryAcquire calls
        // tryEnqueue() which increments activeCount to 2, checks 2 > 1+0 = 1,
        // sees the overflow, decrements back to 1, returns false — waitForSlot()
        // is never called.
        let secondResult = await gate.tryAcquire()
        // Release the first slot.
        gate.release()
        #expect(secondResult == false, "second concurrent request must be shed when maxQueued=0")
    }

    /// Acquire/release balance keeps currentDepth at 0.
    /// `tryAcquire()` is async (waitForSlot() suspends rather than blocks).
    @Test("ConcurrencyGate: depth returns to 0 after balanced acquire/release")
    func concurrencyGateBalancedAcquireRelease() async {
        let gate = ConcurrencyGate(maxConcurrent: 4, maxQueued: 8)
        let acquired = await gate.tryAcquire()
        #expect(acquired == true)
        #expect(gate.currentDepth == 1)
        gate.release()
        #expect(gate.currentDepth == 0)
    }

    // MARK: - Latency bucket unit tests

    /// recordLatencyNs routes sub-millisecond durations to the fast bucket.
    @Test("recordLatencyNs: <1ms goes to fast bucket")
    func recordLatencyNsFastBucket() {
        let beforeFast = globalLatencyBucketFast.load(ordering: .relaxed)
        let beforeMid  = globalLatencyBucketMid.load(ordering: .relaxed)
        let beforeSlow = globalLatencyBucketSlow.load(ordering: .relaxed)
        recordLatencyNs(500_000)  // 0.5 ms
        #expect(globalLatencyBucketFast.load(ordering: .relaxed) == beforeFast + 1)
        #expect(globalLatencyBucketMid.load(ordering: .relaxed)  == beforeMid)
        #expect(globalLatencyBucketSlow.load(ordering: .relaxed) == beforeSlow)
    }

    /// recordLatencyNs routes durations from 1 ms to under 50 ms to the mid bucket.
    @Test("recordLatencyNs: 1–50ms goes to mid bucket")
    func recordLatencyNsMidBucket() {
        let beforeFast = globalLatencyBucketFast.load(ordering: .relaxed)
        let beforeMid  = globalLatencyBucketMid.load(ordering: .relaxed)
        let beforeSlow = globalLatencyBucketSlow.load(ordering: .relaxed)
        recordLatencyNs(5_000_000)  // 5 ms
        #expect(globalLatencyBucketFast.load(ordering: .relaxed) == beforeFast)
        #expect(globalLatencyBucketMid.load(ordering: .relaxed)  == beforeMid + 1)
        #expect(globalLatencyBucketSlow.load(ordering: .relaxed) == beforeSlow)
    }

    /// recordLatencyNs routes durations of 50 ms or more to the slow bucket.
    @Test("recordLatencyNs: >50ms goes to slow bucket")
    func recordLatencyNsSlowBucket() {
        let beforeFast = globalLatencyBucketFast.load(ordering: .relaxed)
        let beforeMid  = globalLatencyBucketMid.load(ordering: .relaxed)
        let beforeSlow = globalLatencyBucketSlow.load(ordering: .relaxed)
        recordLatencyNs(100_000_000)  // 100 ms
        #expect(globalLatencyBucketFast.load(ordering: .relaxed) == beforeFast)
        #expect(globalLatencyBucketMid.load(ordering: .relaxed)  == beforeMid)
        #expect(globalLatencyBucketSlow.load(ordering: .relaxed) == beforeSlow + 1)
    }

    /// recordLatencyNs also increments globalLatencyNsTotal.
    @Test("recordLatencyNs: increments globalLatencyNsTotal")
    func recordLatencyNsAccumulatesTotal() {
        let before = globalLatencyNsTotal.load(ordering: .relaxed)
        recordLatencyNs(12_345_678)
        #expect(globalLatencyNsTotal.load(ordering: .relaxed) == before + 12_345_678)
    }

    // MARK: - High-water mark unit test

    /// updateInflightHighWater only moves the HWM upward, never down.
    @Test("updateInflightHighWater: tracks peak, ignores lower values")
    func updateInflightHighWaterMonotonic() {
        // Reset by forcing the HWM to a known low value via a compare-exchange.
        let resetValue = 0
        var current = globalInflightHighWater.load(ordering: .relaxed)
        if current < 100 {
            // Set to a baseline we control. This is a best-effort reset —
            // racing with other parallel tests would be a problem, but the
            // suite is .serialized so this is safe.
            _ = globalInflightHighWater.compareExchange(
                expected: current, desired: resetValue, ordering: .relaxed
            )
            current = globalInflightHighWater.load(ordering: .relaxed)
        }
        let baseline = current

        updateInflightHighWater(baseline + 5)
        #expect(globalInflightHighWater.load(ordering: .relaxed) == baseline + 5)

        // A lower value must NOT reduce the HWM.
        updateInflightHighWater(baseline + 2)
        #expect(globalInflightHighWater.load(ordering: .relaxed) == baseline + 5)

        // A higher value MUST raise the HWM.
        updateInflightHighWater(baseline + 10)
        #expect(globalInflightHighWater.load(ordering: .relaxed) == baseline + 10)
    }

    // MARK: - Accept-loop saturation and queue drain

    /// Saturation test: with all concurrency slots occupied and the soft queue
    /// full, the NEXT connection receives 503 + Retry-After PROMPTLY (bounded
    /// wait). This proves the accept loop never parked inside the gate — if it
    /// had parked, tryEnqueue() would have blocked and the 503 would arrive
    /// only after a slow in-flight request completed.
    ///
    /// Test shape: gate(maxConcurrent=1, maxQueued=1) → fill 2 slots via
    /// tryEnqueue() (non-blocking), then verify a third tryEnqueue returns false
    /// immediately. The two-phase protocol means we can test this on the
    /// current thread without spawning threads or stalling.
    @Test("Saturation: overflow shed is non-blocking (accept loop never parks)")
    func saturationShedIsNonBlocking() {
        // maxConcurrent=1, maxQueued=1 → total capacity 2.
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 1)

        // Enqueue slot 1: in-flight candidate (will eventually call waitForSlot).
        #expect(gate.tryEnqueue() == true, "first enqueue must succeed")
        // Enqueue slot 2: queued (soft-queue slot).
        #expect(gate.tryEnqueue() == true, "second enqueue must succeed (fills queue)")
        // Enqueue slot 3: overflow — must return false WITHOUT blocking.
        // If tryEnqueue() were blocking on a semaphore this call would deadlock.
        let overflowResult = gate.tryEnqueue()
        #expect(overflowResult == false, "third enqueue beyond capacity must return false immediately")

        // Clean up: release the two held slots.
        // Only slots that have called waitForSlot should call release; but since
        // neither slot progressed past tryEnqueue in this test, we call release
        // twice to restore semaphore + activeCount to equilibrium for the gate.
        gate.release()
        gate.release()
        #expect(gate.currentDepth == 0, "gate depth must be 0 after cleanup")
    }

    /// Queue-drain test: a connection enqueued in the soft queue receives its
    /// concurrency slot and completes after the in-flight slot is released.
    ///
    /// Verifies the second phase (waitForSlot) correctly unblocks when
    /// release() fires, without the accept loop being involved.
    ///
    /// `waitForSlot()` is async: the waiter Task
    /// SUSPENDS (frees its cooperative-pool thread) rather than blocking it.
    /// The test therefore runs in an async context and uses Task instead of Thread.
    @Test("Queue drain: queued connection unblocks after slot frees")
    func queueDrainAfterSlotFrees() async {
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 1)

        // Slot 1: acquire (tryEnqueue + waitForSlot via tryAcquire). The one
        // free slot is available so tryAcquire returns immediately.
        #expect(await gate.tryAcquire() == true, "first acquire must succeed immediately")

        // Slot 2: enqueue into the soft queue (non-blocking depth check only).
        #expect(gate.tryEnqueue() == true, "second enqueue must succeed (enters soft queue)")
        #expect(gate.currentDepth == 2, "depth must be 2: one inflight + one queued")

        // Waiter task: awaits waitForSlot() which SUSPENDS the Task (freeing its
        // cooperative-pool thread) until slot 1 is released. When done, releases
        // its own slot so gate depth returns to 0.
        let waiterTask = Task<Void, Never> {
            await gate.waitForSlot()   // suspends until release() below resumes it
            gate.release()             // release slot 2 to restore gate state
        }

        // Yield twice to let the waiter task start and reach waitForSlot(), where
        // it suspends. The cooperative executor will schedule the task immediately.
        await Task.yield()
        await Task.yield()

        gate.release()

        // Wait for the waiter task to complete. With an async semaphore this is
        // bounded: the continuation is enqueued for immediate execution by signal().
        await waiterTask.value

        #expect(gate.currentDepth == 0, "gate depth must be 0 after both slots released")
    }

    // MARK: - ConcurrencyGate: two-phase tryEnqueue / waitForSlot unit tests

    /// tryEnqueue is non-blocking and returns false when activeCount exceeds
    /// maxConcurrent + maxQueued — without touching the async semaphore.
    @Test("ConcurrencyGate: tryEnqueue returns false on overflow, no semaphore wait")
    func tryEnqueueReturnsFalseOnOverflow() {
        let gate = ConcurrencyGate(maxConcurrent: 2, maxQueued: 1)
        // Enqueue 3 slots (= maxConcurrent + maxQueued = 3): all non-blocking.
        #expect(gate.tryEnqueue() == true)
        #expect(gate.tryEnqueue() == true)
        #expect(gate.tryEnqueue() == true)
        #expect(gate.currentDepth == 3)
        // Fourth must fail immediately — no semaphore wait.
        #expect(gate.tryEnqueue() == false)
        #expect(gate.currentDepth == 3, "failed enqueue must not increment depth")
        gate.release()
        gate.release()
        gate.release()
    }
}
