import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

struct ModelHostRecheckAfterCompileTests {
    enum RecheckRow: String, CaseIterable, Sendable {
        case waiting, waitingJoined, waitingHeld, refusal, off, notLanded, lower, held, best, equal, better, running
    }

    @Test("compile recheck changes only the named landed states", arguments: RecheckRow.allCases)
    func recheckAfterCompile(_ row: RecheckRow) async {
        let model = "recheck-model"
        let host = ModelHost(loaders: ModelHostLoaders())
        switch row {
        case .waiting, .waitingHeld, .notLanded:
            await host.record(model, failure: ModelCompileAhead.Waiting(model: model))
        case .waitingJoined:
            await host.record(model, failure: ModelCompileAhead.Waiting(model: model,
                reason: "gpu: compiled entry missing; compiling ahead; cpu: cpu load failed"))
        case .refusal:
            await host.record(model, failure: ModelEngineRefusal(model: model, reason: "refused"))
        case .off:
            await host.record(model, failure: ModelHostError.notHosted(model))
        case .lower, .held, .best, .equal, .better:
            await host.record(model, placement: HostedPlacement(unit: row == .best ? .cpu : row == .better ? .neuralEngine : .gpu,
                                                                fallbackReason: "lower"))
        case .running:
            await host.record(model, placement: HostedPlacement(unit: .gpu))
        }
        let before = await host.loadStates()
        if row == .waitingJoined {
            #expect(before == [ModelLoadStatus(model: model, state: .waiting, unit: nil,
                reason: "gpu: compiled entry missing; compiling ahead; cpu: cpu load failed")])
        }
        let landedUnit: ModelComputeUnit = row == .equal || row == .better || row == .waitingJoined ? .gpu : .neuralEngine
        let outcome: ModelUnitCompile.Outcome = row == .notLanded ? .failed("not compiled") : .compiled
        await host.recheckAfterCompile(model: model, unit: landedUnit,
            compiles: [ModelUnitCompile(model: model, unit: landedUnit, outcome: outcome)],
            queueHoldsMore: row == .held || row == .waitingHeld)
        switch row {
        case .waiting, .waitingJoined, .waitingHeld:
            #expect(await host.loadStates().isEmpty)
            #expect(await host.unit(for: model) == .neuralEngine)
        case .lower:
            #expect(await host.loadStates() == [ModelLoadStatus(model: model, state: .runningLower, unit: .gpu,
                reason: "compiled entry in place on neural-engine; moving up between requests")])
            #expect(await host.loadStates().first?.moveUpUnit == .neuralEngine)
        case .held:
            #expect(await host.loadStates() == before)
            #expect(await host.loadStates().first?.moveUpUnit == nil)
            await host.recheckAfterCompile(model: model, unit: .cpu,
                compiles: [ModelUnitCompile(model: model, unit: .cpu, outcome: .failed("compile failed"))],
                queueHoldsMore: false)
            #expect(await host.loadStates() == [ModelLoadStatus(model: model, state: .runningLower, unit: .gpu,
                reason: "compiled entry in place on neural-engine; moving up between requests")])
            #expect(await host.loadStates().first?.moveUpUnit == .neuralEngine)
        case .best:
            #expect(await host.loadStates().first?.moveUpUnit == .neuralEngine)
            await host.recheckAfterCompile(model: model, unit: .gpu,
                compiles: [ModelUnitCompile(model: model, unit: .gpu, outcome: .compiled)], queueHoldsMore: false)
            #expect(await host.loadStates() == [ModelLoadStatus(model: model, state: .runningLower, unit: .cpu,
                reason: "compiled entry in place on neural-engine; moving up between requests")])
            #expect(await host.loadStates().first?.moveUpUnit == .neuralEngine)
        default:
            #expect(await host.loadStates() == before)
        }
    }

    enum RecheckDuringLoadRow: String, CaseIterable, Sendable {
        case waiting, landed, best, held
    }

    @Test("a compile landing during a load is applied when it records", arguments: RecheckDuringLoadRow.allCases)
    func recheckDuringLoad(_ row: RecheckDuringLoadRow) async throws {
        let entered = AsyncStream.makeStream(of: Void.self)
        let gate = RefusalGate()
        let host = ModelHost(loaders: ModelHostLoaders(spanEncoders: ["flight": { _, _ in
            entered.continuation.yield()
            await gate.wait()
            if row == .waiting { throw ModelCompileAhead.Waiting(model: "flight") }
            return RecheckLowerEncoder()
        }]))
        let load = Task { try await host.encode(model: "flight", kind: .span, texts: ["a"]) }
        for await _ in entered.stream { break }
        await host.recheckAfterCompile(model: "flight", unit: .neuralEngine,
            compiles: [ModelUnitCompile(model: "flight", unit: .neuralEngine, outcome: .alreadyCompiled)],
            queueHoldsMore: row == .held)
        if row == .best {
            await host.recheckAfterCompile(model: "flight", unit: .cpu,
                compiles: [ModelUnitCompile(model: "flight", unit: .cpu, outcome: .compiled)], queueHoldsMore: false)
        }
        await gate.open()
        if row == .waiting {
            await #expect(throws: ModelCompileAhead.Waiting.self) { _ = try await load.value }
            #expect(await host.loadStates().isEmpty)
        } else {
            #expect(try await load.value == [[1]])
            if row == .held {
                #expect(await host.loadStates().first?.moveUpUnit == nil)
                await host.recheckAfterCompile(model: "flight", unit: .cpu,
                    compiles: [ModelUnitCompile(model: "flight", unit: .cpu, outcome: .failed("compile failed"))],
                    queueHoldsMore: false)
            }
            #expect(await host.loadStates() == [ModelLoadStatus(model: "flight", state: .runningLower, unit: .gpu,
                reason: "compiled entry in place on neural-engine; moving up between requests")])
            #expect(await host.loadStates().first?.moveUpUnit == .neuralEngine)
        }
    }

    @Test("moving-up status parses only exact reasons in runningLower", arguments: [
        (ModelComputeUnit.neuralEngine, ModelLoadState.runningLower, "compiled entry in place on neural-engine; moving up between requests", ModelComputeUnit?.some(.neuralEngine)),
        (.gpu, .runningLower, "compiled entry in place on gpu; moving up between requests", .some(.gpu)),
        (.cpu, .runningLower, "compiled entry in place on cpu; moving up between requests", .some(.cpu)),
        (.gpu, .running, "compiled entry in place on gpu; moving up between requests", nil),
        (.gpu, .runningLower, "compiled entry in place on gpu; moving up between requests!", nil),
    ])
    func moveUpUnit(_ unit: ModelComputeUnit, _ state: ModelLoadState, _ reason: String, _ expected: ModelComputeUnit?) {
        if expected != nil { #expect(ModelLoadStatus.movingUpReason(to: unit) == reason) }
        #expect(ModelLoadStatus(model: "m", state: state, unit: .cpu, reason: reason).moveUpUnit == expected)
    }

    enum HeldMoveUpChangeRow: String, CaseIterable, Sendable {
        case refusal, off, running
    }

    @Test("a held move-up is dropped when the model's state changes", arguments: HeldMoveUpChangeRow.allCases)
    func heldMoveUpDroppedOnStateChange(_ row: HeldMoveUpChangeRow) async {
        let model = "held-change"
        let host = ModelHost(loaders: ModelHostLoaders())
        await host.record(model, placement: HostedPlacement(unit: .gpu, fallbackReason: "lower"))
        await host.recheckAfterCompile(model: model, unit: .neuralEngine,
            compiles: [ModelUnitCompile(model: model, unit: .neuralEngine, outcome: .compiled)], queueHoldsMore: true)
        switch row {
        case .refusal: await host.record(model, failure: ModelEngineRefusal(model: model, reason: "refused"))
        case .off: await host.record(model, failure: ModelHostError.notHosted(model))
        case .running: await host.record(model, placement: HostedPlacement(unit: .neuralEngine))
        }
        await host.record(model, placement: HostedPlacement(unit: .gpu, fallbackReason: "lower"))
        await host.recheckAfterCompile(model: model, unit: .cpu,
            compiles: [ModelUnitCompile(model: model, unit: .cpu, outcome: .failed("compile failed"))],
            queueHoldsMore: false)
        #expect(await host.loadStates() == [ModelLoadStatus(model: model, state: .runningLower, unit: .gpu,
            reason: "lower")])
        #expect(await host.loadStates().first?.moveUpUnit == nil)
    }

    enum DiscardedLandingRow: String, CaseIterable, Sendable {
        case dropped, keptByOtherLoad
    }

    @Test("a landing kept for a discarded load is dropped when it ends unless another load is in flight",
          arguments: DiscardedLandingRow.allCases)
    func discardedLoadLanding(_ row: DiscardedLandingRow) async throws {
        let packageDescriptor = try validDescriptor()
        let model = packageDescriptor.packageID
        let entered = AsyncStream.makeStream(of: Void.self)
        let backendGate = RefusalGate()
        let encoderGate = RefusalGate()
        let host = ModelHost(loaders: ModelHostLoaders(spanEncoders: [model: { _, _ in
            entered.continuation.yield()
            await encoderGate.wait()
            return RecheckLowerEncoder()
        }], backends: { descriptor, _ in
            entered.continuation.yield()
            await backendGate.wait()
            return (RefusingRunBackend(packageID: descriptor.packageID), HostedPlacement(unit: .gpu, fallbackReason: "lower"))
        }))
        let discarded = Task { try await host.loadBackend(packageDescriptor, judgeTemplateSHA256: nil) }
        var loadsEntered = 0
        for await _ in entered.stream {
            loadsEntered += 1
            if loadsEntered == 1, row == .keptByOtherLoad {
                Task { _ = try await host.encode(model: model, kind: .span, texts: ["a"]) }
                continue
            }
            break
        }
        await host.unloadBackend(model)
        await host.recheckAfterCompile(model: model, unit: .neuralEngine,
            compiles: [ModelUnitCompile(model: model, unit: .neuralEngine, outcome: .compiled)], queueHoldsMore: false)
        await backendGate.open()
        await #expect(throws: ModelHostError.unloaded(model)) { _ = try await discarded.value }
        switch row {
        case .dropped:
            _ = try await host.loadBackend(packageDescriptor, judgeTemplateSHA256: nil)
            #expect(await host.loadStates() == [ModelLoadStatus(model: model, state: .runningLower, unit: .gpu,
                reason: "lower")])
            #expect(await host.loadStates().first?.moveUpUnit == nil)
        case .keptByOtherLoad:
            await encoderGate.open()
            #expect(try await host.encode(model: model, kind: .span, texts: ["a"]) == [[1]])
            #expect(await host.loadStates() == [ModelLoadStatus(model: model, state: .runningLower, unit: .gpu,
                reason: "compiled entry in place on neural-engine; moving up between requests")])
            #expect(await host.loadStates().first?.moveUpUnit == .neuralEngine)
        }
    }
}
