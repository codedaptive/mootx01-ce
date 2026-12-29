import ServingLibTestSupport
import Testing
@testable import ServingLib

@Suite struct ConcurrencyGateFIFOTests {
    @Test func freedSlotGoesToTheOldestWaiter() async throws {
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 2)
        let order = OrderRecorder()
        try #require(await gate.tryAcquire())

        let waiterA = Task {
            let admitted = await gate.tryAcquire()
            order.record("A")
            gate.release()
            return admitted
        }
        for _ in 0..<10_000 where gate.waiterCount < 1 {
            await Task.yield()
        }
        try #require(gate.waiterCount == 1)
        let waiterB = Task {
            let admitted = await gate.tryAcquire()
            order.record("B")
            gate.release()
            return admitted
        }
        for _ in 0..<10_000 where gate.waiterCount < 2 {
            await Task.yield()
        }
        try #require(gate.waiterCount == 2)
        gate.release()

        #expect(await waiterA.value)
        #expect(await waiterB.value)
        #expect(order.recorded == ["A", "B"])
        #expect(gate.currentDepth == 0)
    }
}
