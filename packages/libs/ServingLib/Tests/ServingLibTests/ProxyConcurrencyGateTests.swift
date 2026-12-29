import Testing
@testable import ServingLib

@Suite struct ProxyConcurrencyGateTests {
    @Test func acquireAndReleaseTrackCount() async {
        let gate = ProxyConcurrencyGate(maxConcurrent: 4)
        #expect(await gate.currentInFlight == 0)
        await gate.acquire()
        await gate.acquire()
        await gate.acquire()
        #expect(await gate.currentInFlight == 3)
        await gate.acquire()
        #expect(await gate.currentInFlight == 4)
        await gate.release()
        await gate.release()
        #expect(await gate.currentInFlight == 2)
        await gate.release()
        await gate.release()
        #expect(await gate.currentInFlight == 0)
    }

    @Test func gateBlocksAtCapacity() async throws {
        let gate = ProxyConcurrencyGate(maxConcurrent: 16)
        for _ in 0..<16 {
            await gate.acquire()
        }
        #expect(await gate.currentInFlight == 16)
        let seventeenth = Task {
            await gate.acquire()
        }
        for _ in 0..<10_000 where await gate.waiterCount < 1 {
            await Task.yield()
        }
        try #require(await gate.waiterCount == 1)
        #expect(await gate.currentInFlight == 16)
        await gate.release()
        await seventeenth.value
        #expect(await gate.currentInFlight == 16)
        #expect(await gate.waiterCount == 0)
        for _ in 0..<16 {
            await gate.release()
        }
        #expect(await gate.currentInFlight == 0)
    }

    @Test func releasedSlotsRestoreThroughput() async {
        let gate = ProxyConcurrencyGate(maxConcurrent: 3)
        await gate.acquire()
        await gate.acquire()
        await gate.acquire()
        await gate.release()
        await gate.release()
        await gate.release()
        await gate.acquire()
        await gate.acquire()
        await gate.acquire()
        #expect(await gate.currentInFlight == 3)
        await gate.release()
        await gate.release()
        await gate.release()
    }

    @Test func unmatchedReleaseLeavesCapacityUnchanged() async throws {
        let gate = ProxyConcurrencyGate(maxConcurrent: 2)
        await gate.release()
        #expect(await gate.currentInFlight == 0)
        await gate.acquire()
        await gate.acquire()
        #expect(await gate.currentInFlight == 2)
        let third = Task {
            await gate.acquire()
        }
        for _ in 0..<10_000 where await gate.waiterCount < 1 {
            await Task.yield()
        }
        try #require(await gate.waiterCount == 1)
        #expect(await gate.currentInFlight == 2)
        await gate.release()
        await third.value
        await gate.release()
        await gate.release()
    }
}
