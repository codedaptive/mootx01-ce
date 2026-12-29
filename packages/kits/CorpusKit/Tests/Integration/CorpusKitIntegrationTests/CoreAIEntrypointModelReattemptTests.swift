// Integration: the actor's re-attempt drives a real CoreAICallGate, whose calls run on its Dispatch task executor.
import Dispatch
import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

private struct FakeModel: Sendable, Equatable {
    let id: Int
}

private struct FakeFunction: Sendable, Equatable {
    let id: Int
}

private typealias TestActor = CoreAIEntrypointActor<FakeModel, FakeFunction>

private let bounds = CoreAICallBounds(run: .seconds(30), sleep: { _ in })

private func killGate(_ gate: CoreAICallGate, hold: Latch) async {
    _ = try? await gate.run("prediction") { await hold.wait(); return 0 }
}

private func makeModel(
    gate: CoreAICallGate, ladder: ShapeLadder, policy: EngineLoadPolicy? = nil,
    open: @escaping @Sendable (ComputePlacement.Unit) async throws -> TestActor.Loaded
) -> TestActor {
    let t0 = ContinuousClock.now
    return TestActor(
        modelID: "model-reattempt", inputNames: ["input"], outputName: "output", requestedUnit: .neuralEngine,
        policy: policy ?? EngineLoadPolicy(tries: 1, backoff: [], reattemptInterval: .seconds(60), sleep: { _ in }, now: { t0 }),
        gate: gate, loaded: (FakeModel(id: 1), ladder, FakeFunction(id: 1)),
        placement: .fallback(.gpu, reason: "busy"), open: open)
}

extension PoolHeldSuites {
@Suite("Core AI entrypoint model reattempt")
struct CoreAIEntrypointModelReattemptTests {
    @Test("a refused reattempt resumes the model actor while the pool is held")
    func reattemptResumesActorWhilePoolIsHeld() async {
        await #expect(processExitsWith: .success) {
            let hold = PoolHold(count: ProcessInfo.processInfo.activeProcessorCount)
            let (started, signal) = AsyncStream<Void>.makeStream()
            let gate = CoreAICallGate(modelID: "model-reattempt", bounds: .live)
            guard let ladder = try? ShapeLadder(entrypointNames: ["r1_l32", "r16_l128"]) else { exit(EXIT_FAILURE) }
            let t0 = ContinuousClock.now
            let policy = EngineLoadPolicy(tries: 1, backoff: [], reattemptInterval: .seconds(60),
                                          sleep: { _ in }, now: { t0 }, refusalRule: .wait,
                                          noteRefusal: { hold.fire() })
            let model = makeModel(gate: gate, ladder: ladder, policy: policy) { _ in
                { signal.yield(()); hold.waitUntilHeld() }()
                throw EncoderError.engineRefused("engine refused")
            }
            let caller = Task { await model.reattemptEngine() }
            var iterator = started.makeAsyncIterator()
            _ = await iterator.next()
            hold.startHolders()
            await caller.value
            let placement = await model.computePlacement()
            guard hold.firedWhileHeld,
                  placement == .fallback(.gpu, reason: "engineRefused(\"engine refused\")") else { exit(EXIT_FAILURE) }
            exit(EXIT_SUCCESS)
        }
    }

    @Test("death during a returning reattempt installs nothing")
    func diesDuringReturningReattempt() async throws {
        let hold = Latch()
        let gate = CoreAICallGate(modelID: "model-reattempt", bounds: bounds)
        let ladder = try ShapeLadder(entrypointNames: ["r1_l32", "r16_l128"])
        let calls = CallCount()
        let model = makeModel(gate: gate, ladder: ladder) { _ in
            calls.add()
            await killGate(gate, hold: hold)
            return (FakeModel(id: 2), ladder, FakeFunction(id: 2))
        }

        await model.reattemptEngine()

        #expect(await model.model == FakeModel(id: 1))
        #expect(await model.generation == 0)
        #expect(await model.functions == ["r1_l32": FakeFunction(id: 1)])
        #expect(await model.computePlacement() == .fallback(.gpu, reason: "busy"))
        #expect(calls.value == 1)
        // Actor run requires Core AI; its first dead check is represented here by the same gate's next run.
        do {
            _ = try await gate.run("next prediction") { 1 }
            Issue.record("expected a dead model")
        } catch let EncoderError.modelDead(reason) {
            #expect(reason == "model-reattempt: dead since prediction did not return within 30.0 seconds")
        } catch {
            Issue.record("unexpected error: \(error)")
        }
        await hold.open()
    }

    @Test("a live refused reattempt updates only the fallback reason")
    func liveStayed() async throws {
        let hold = Latch()
        let gate = CoreAICallGate(modelID: "model-reattempt", bounds: bounds)
        let ladder = try ShapeLadder(entrypointNames: ["r1_l32", "r16_l128"])
        let calls = CallCount()
        let model = makeModel(gate: gate, ladder: ladder) { _ in
            calls.add()
            throw EncoderError.engineRefused("engine refused")
        }

        await model.reattemptEngine()

        #expect(await model.model == FakeModel(id: 1))
        #expect(await model.generation == 0)
        #expect(await model.functions == ["r1_l32": FakeFunction(id: 1)])
        #expect(await model.computePlacement() == .fallback(.gpu, reason: "engineRefused(\"engine refused\")"))
        #expect(calls.value == 1)
        await hold.open()
    }

    @Test("a live successful reattempt installs the loaded model and probe")
    func liveMoved() async throws {
        let hold = Latch()
        let gate = CoreAICallGate(modelID: "model-reattempt", bounds: bounds)
        let ladder = try ShapeLadder(entrypointNames: ["r1_l32", "r16_l128"])
        let calls = CallCount()
        let model = makeModel(gate: gate, ladder: ladder) { _ in
            calls.add()
            return (FakeModel(id: 2), ladder, FakeFunction(id: 2))
        }

        await model.reattemptEngine()

        #expect(await model.model == FakeModel(id: 2))
        #expect(await model.generation == 1)
        #expect(await model.functions == ["r1_l32": FakeFunction(id: 2)])
        #expect(await model.computePlacement() == .neuralEngine)
        #expect(calls.value == 1)
        await hold.open()
    }

    @Test("a gate dead before a reattempt starts no load and changes nothing")
    func deadBeforeReattempt() async throws {
        let hold = Latch()
        let gate = CoreAICallGate(modelID: "model-reattempt", bounds: bounds)
        let ladder = try ShapeLadder(entrypointNames: ["r1_l32", "r16_l128"])
        let calls = CallCount()
        let model = makeModel(gate: gate, ladder: ladder) { _ in
            calls.add()
            return (FakeModel(id: 2), ladder, FakeFunction(id: 2))
        }
        await killGate(gate, hold: hold)

        await model.reattemptEngine()

        #expect(await model.model == FakeModel(id: 1))
        #expect(await model.generation == 0)
        #expect(await model.functions == ["r1_l32": FakeFunction(id: 1)])
        #expect(await model.computePlacement() == .fallback(.gpu, reason: "busy"))
        #expect(calls.value == 0)
        await hold.open()
    }
}
}
