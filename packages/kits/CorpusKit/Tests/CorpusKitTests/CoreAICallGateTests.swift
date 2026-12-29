import Dispatch
import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("Core AI call gate")
struct CoreAICallGateTests {
    @Test("a stuck prediction ends at its deadline")
    func runDeadline() async {
        let stall = AsyncStall()
        let durations = DurationRecorder()
        let gate = CoreAICallGate(modelID: "model-a", bounds: Self.bounds(durations) { _ in await stall.started.wait() })
        do {
            _ = try await gate.run("prediction") { await stall.wait(); return 1 }
            Issue.record("expected a deadline")
        } catch let EncoderError.deadlineExceeded(text) {
            #expect(text.contains("model-a"))
            #expect(text.contains("prediction"))
            #expect(text.contains("within 30.0 seconds"))
            #expect(!text.localizedCaseInsensitiveContains("transient"))
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        #expect(durations.values == [.seconds(30)])
        await stall.end()
    }

    @Test("a dead gate calls neither the next prediction nor its timer")
    func deadGateSkipsRunAndTimer() async {
        let stall = AsyncStall()
        let timers = CallCount()
        let calls = CallCount()
        let durations = DurationRecorder()
        let gate = CoreAICallGate(modelID: "model-b", bounds: Self.bounds(durations) { _ in
            timers.add()
            await stall.started.wait()
        })
        await #expect(throws: EncoderError.self) {
            _ = try await gate.run("prediction") { await stall.wait(); return 1 }
        }
        do {
            _ = try await gate.run("next") { calls.add(); return 2 }
            Issue.record("expected a dead model")
        } catch let EncoderError.modelDead(text) {
            #expect(text.contains("model-b"))
            #expect(text.contains("prediction"))
            #expect(text.contains("within 30.0 seconds"))
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        #expect(calls.value == 0)
        #expect(timers.value == 1)
        #expect(durations.values == [.seconds(30)])
        await stall.end()
    }

    @Test("a runtime error is rethrown once and the dead reason hides its text")
    func runtimeErrorKillsModel() async {
        let timer = NeverTimer()
        let calls = CallCount()
        let gate = CoreAICallGate(modelID: "model-c", bounds: Self.bounds { _ in try await timer.wait() })
        do {
            _ = try await gate.run("prediction") { () async throws -> Int in throw RuntimeFault(marker: 73) }
            Issue.record("expected the original runtime error")
        } catch let error as RuntimeFault {
            #expect(error == RuntimeFault(marker: 73))
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        do {
            _ = try await gate.run("prediction") { calls.add(); return 1 }
            Issue.record("expected a dead model")
        } catch let error as EncoderError {
            guard case .modelDead(let text) = error else { Issue.record("expected modelDead"); return }
            #expect(text.contains("model-c"))
            #expect(text.contains("prediction"))
            #expect(!text.contains("transient"))
            #expect(!text.contains("KernelError"))
            #expect(!EngineLoadPolicy.isTransient(error))
            #expect(!EngineLoadPolicy.isRefusal(error))
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        #expect(calls.value == 0)
    }

    @Test("a blocked lookup leaves the caller actor free and ends on the caller's cancellation, the model live")
    func lookupDoesNotBlockActor() async {
        let stall = SyncStall()
        let gate = CoreAICallGate(modelID: "model-d", bounds: Self.bounds { _ in try await NeverTimer().wait() })
        let caller = LookupCaller(gate: gate)
        let lookup = Task { try await caller.lookup(stall) }
        await stall.waitFor(stall.started)
        #expect(await caller.otherCall() == 42)
        lookup.cancel()
        await #expect(throws: CancellationError.self) { _ = try await lookup.value }
        #expect(gate.deadReason == nil)
        stall.release.signal()
        await stall.waitFor(stall.finished)
    }

    @Test("a lookup and offPool start no timer; the op's value or error comes back unchanged, marking nothing",
          arguments: CoreAICallGateTests.untimedRows)
    func untimedCalls(_ row: UntimedRow) async {
        let timers = InlineTimerExecutor()
        let durations = DurationRecorder()
        let calls = CallCount()
        let gate = CoreAICallGate(modelID: "model-u", bounds: Self.bounds(durations) { _ in try await NeverTimer().wait() })
        await CoreAICallGate.$timerExecutor.withValue(timers) {
            if row.deadFirst {
                _ = try? await gate.run("prediction") { () async throws -> Int in throw RuntimeFault(marker: 1) }
            }
            let (timersBefore, sleepsBefore, deadBefore) = (timers.jobCount, durations.values.count, gate.deadReason)
            let result = await Self.untimedResult { try await row.call(gate) { calls.add(); return try row.op() } }
            #expect(result == row.expected)
            #expect(calls.value == row.opCalls)
            #expect(timers.jobCount == timersBefore, "a timer task was started")
            #expect(durations.values.count == sleepsBefore, "the bounds' sleep was called")
            #expect(gate.deadReason == deadBefore)
        }
    }
}
