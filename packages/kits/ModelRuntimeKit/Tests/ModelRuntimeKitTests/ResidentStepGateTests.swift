// codechi:test zut
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKitProviders

struct ResidentStepGateTests {
    @Test(arguments: [false, true])
    func oneStepRunsOneAtATimeInOrder(cancelMiddle: Bool) async {
        let gate = ResidentStepGate()
        let log = StepLog()
        await gate.acquire()
        await log.enter(0)
        for id in 1...3 {
            let waiter = Task {
                await gate.acquire()
                await log.enter(id)
                await Task.yield()
                await log.leave(id)
                await gate.release()
            }
            #expect(await waitForRefusalState { await gate.waiting == id })
            if cancelMiddle && id == 2 { waiter.cancel() }
        }
        #expect(await log.events == ["in:0"])
        await log.leave(0)
        await gate.release()
        Task {
            await gate.acquire()
            await log.enter(4)
            await log.leave(4)
            await gate.release()
        }
        #expect(await waitForRefusalState { await log.events.count == 10 })
        #expect(await log.events == ["in:0", "out:0", "in:1", "out:1", "in:2", "out:2", "in:3", "out:3", "in:4", "out:4"])
        #expect(await log.peak == 1)
    }

    @Test
    func differentStepsRunIndependently() async {
        let prefill = ResidentStepGate()
        let decode = ResidentStepGate()
        let log = StepLog()
        await prefill.acquire()
        await log.enter(0)
        Task {
            await decode.acquire()
            await log.enter(1)
            await log.leave(1)
            await decode.release()
        }
        #expect(await waitForRefusalState { await log.events.count == 3 })
        await log.leave(0)
        await prefill.release()
        #expect(await waitForRefusalState { await log.events.count == 4 })
        #expect(await log.events == ["in:0", "in:1", "out:1", "out:0"])
        #expect(await log.peak == 2)
    }
}
