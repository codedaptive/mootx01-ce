import Foundation
import Testing
@testable import VaultKit

/// A wrong exclusion that never hands over would hang a test; the time limit turns that into a
/// failure.
@Suite(.timeLimit(.minutes(1)))
struct EstateImportExclusionTests {
    private struct BodyFailed: Error {}

    /// Records the order in which waiters got the exclusion.
    private actor Order {
        var served: [Int] = []
        func append(_ waiter: Int) { served.append(waiter) }
    }

    @Test func waitersAreServedInTheOrderTheyCalledAcquire() async throws {
        let exclusion = EstateImportExclusion()
        let estate = UUID()
        let order = Order()
        try await exclusion.acquire(estate)
        var waiters: [Task<Void, any Error>] = []
        for waiter in 1...3 {
            waiters.append(Task {
                try await exclusion.acquire(estate)
                await order.append(waiter)
                exclusion.release(estate)
            })
            await waitUntil(exclusion, estate, hasWaiters: waiter)
        }
        exclusion.release(estate)
        for waiter in waiters { try await waiter.value }
        #expect(await order.served == [1, 2, 3])
        #expect(exclusion.waiterCount(estate) == nil)
    }

    @Test func aThrowingBodyReleasesTheExclusion() async throws {
        let exclusion = EstateImportExclusion()
        let estate = UUID()
        var ran = 0
        await #expect(throws: BodyFailed.self) {
            try await exclusion.withExclusion(estate) {
                ran += 1
                throw BodyFailed()
            }
        }
        #expect(ran == 1)
        #expect(exclusion.waiterCount(estate) == nil)
    }

    @Test func aHolderCancelledWhileHoldingReleasesTheExclusion() async throws {
        let exclusion = EstateImportExclusion()
        let estate = UUID()
        let (holding, signalHolding) = AsyncStream.makeStream(of: Void.self)
        // Never yields: iterating it ends only when the iterating task is cancelled.
        let (untilCancelled, keepOpen) = AsyncStream.makeStream(of: Void.self)
        let holder = Task {
            try await exclusion.withExclusion(estate) {
                signalHolding.yield()
                for await _ in untilCancelled {}
                try Task.checkCancellation()
            }
        }
        for await _ in holding { break }
        #expect(exclusion.waiterCount(estate) == 0)
        holder.cancel()
        await #expect(throws: CancellationError.self) { try await holder.value }
        #expect(exclusion.waiterCount(estate) == nil)
        keepOpen.finish()
    }

    @Test func aWaiterCancelledWhileWaitingThrowsAndTheNextWaiterIsServed() async throws {
        let exclusion = EstateImportExclusion()
        let estate = UUID()
        try await exclusion.acquire(estate)
        let cancelled = Task { try await exclusion.acquire(estate) }
        await waitUntil(exclusion, estate, hasWaiters: 1)
        let next = Task { try await exclusion.acquire(estate) }
        await waitUntil(exclusion, estate, hasWaiters: 2)

        cancelled.cancel()
        await #expect(throws: CancellationError.self) { try await cancelled.value }
        #expect(exclusion.waiterCount(estate) == 1)

        exclusion.release(estate)
        try await next.value
        #expect(exclusion.waiterCount(estate) == 0)
        exclusion.release(estate)
        #expect(exclusion.waiterCount(estate) == nil)
    }

    @Test func aWaiterIgnoringCancellationKeepsItsPlaceAndRunsItsBody() async throws {
        let exclusion = EstateImportExclusion()
        let estate = UUID()
        try await exclusion.acquire(estate)
        let tail = Task { try await exclusion.withExclusionIgnoringCancellation(estate) { 42 } }
        await waitUntil(exclusion, estate, hasWaiters: 1)

        tail.cancel()
        #expect(exclusion.waiterCount(estate) == 1)

        exclusion.release(estate)
        #expect(try await tail.value == 42)
        #expect(exclusion.waiterCount(estate) == nil)
    }

    @Test func twoEstatesDoNotBlockEachOther() async throws {
        let exclusion = EstateImportExclusion()
        let first = UUID()
        let second = UUID()
        try await exclusion.acquire(first)
        try await exclusion.acquire(second)
        #expect(exclusion.waiterCount(first) == 0)
        #expect(exclusion.waiterCount(second) == 0)
        exclusion.release(first)
        #expect(exclusion.waiterCount(first) == nil)
        #expect(exclusion.waiterCount(second) == 0)
        exclusion.release(second)
    }

    /// Yields until `count` callers are queued on `estate`, so the next waiter starts after them.
    private func waitUntil(_ exclusion: EstateImportExclusion, _ estate: UUID, hasWaiters count: Int) async {
        while exclusion.waiterCount(estate) != count { await Task.yield() }
    }
}
