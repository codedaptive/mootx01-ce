import Testing
import ServingLib
import ServingLibTestSupport

@Suite struct ConcurrencyGateTests {
    @Test func acquireAndReleaseKeepDepthBalanced() async {
        let gate = ConcurrencyGate(maxConcurrent: 4, maxQueued: 8)
        #expect(await gate.tryAcquire() == true)
        #expect(gate.currentDepth == 1)
        gate.release()
        #expect(gate.currentDepth == 0)
    }

    @Test func zeroQueueGateShedsTheSecondConcurrentRequest() async {
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)
        #expect(await gate.tryAcquire() == true)
        let second = await gate.tryAcquire()
        gate.release()
        #expect(second == false)
    }

    @Test func tryEnqueueShedsPastCapacityWithoutWaiting() {
        let gate = ConcurrencyGate(maxConcurrent: 2, maxQueued: 1)
        #expect(gate.tryEnqueue() == true)
        #expect(gate.tryEnqueue() == true)
        #expect(gate.tryEnqueue() == true)
        #expect(gate.currentDepth == 3)
        #expect(gate.tryEnqueue() == false)
        #expect(gate.currentDepth == 3)
        gate.release()
        gate.release()
        gate.release()
        #expect(gate.currentDepth == 0)
    }

    @Test func queuedRequestGetsTheSlotAfterRelease() async {
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 1)
        #expect(await gate.tryAcquire() == true)
        #expect(gate.tryEnqueue() == true)
        #expect(gate.currentDepth == 2)
        let waiter = Task<Void, Never> {
            await gate.waitForSlot()
            gate.release()
        }
        gate.release()
        await waiter.value
        #expect(gate.currentDepth == 0)
    }

    @Test func installedLivenessMonitorReadsBackTheFirstInstall() {
        let gate = ConcurrencyGate(maxConcurrent: 1, maxQueued: 0)
        #expect(gate.installedLivenessMonitor == nil)
        let first = GateLivenessMonitor(clock: GateLivenessTestClock(), report: { _ in })
        let second = GateLivenessMonitor(clock: GateLivenessTestClock(), report: { _ in })
        #expect(gate.installLivenessMonitor(first) == true)
        #expect(gate.installLivenessMonitor(second) == false)
        #expect(gate.installedLivenessMonitor === first)
        #expect(gate.installedLivenessMonitor?.bound == .seconds(900))
    }
}
