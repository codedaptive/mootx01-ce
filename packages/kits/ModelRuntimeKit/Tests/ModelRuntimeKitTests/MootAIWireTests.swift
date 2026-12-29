import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

/// Worker protocol 6 over a `ModelHost` (MODELRUNTIMEKIT_SPEC § The mootai
/// wire), and the backend loader's own placement (§ The model worker program).
@Suite("mootai wire")
struct MootAIWireTests {
    private typealias P = MootAIProtocol

    @Test("health, a refused version, models not hosted, and a classify for no package")
    func answersOverAnEmptyHost() async throws {
        let host = ModelHost(loaders: ModelHostLoaders())
        let health = P.Request(protocolVersion: P.version, requestID: 1, health: .init())
        #expect(await MootAIWire.unit(for: health, host: host) == nil)
        let healthy = await MootAIWire.decorate(await MootAIWire.answer(health, host: host), host: host)
        #expect(healthy.error == nil && healthy.slots == ChipSlotCount(neuralEngine: 2, gpu: 2, cpu: 2) && healthy.loadState == [])
        let old = P.Request(protocolVersion: 5, requestID: 2, health: .init())
        #expect(await MootAIWire.answer(old, host: host).error == "unsupported mootai protocol 5")
        let encode = P.Request(protocolVersion: P.version, requestID: 3,
                               encode: .init(model: "arctic-embed-s-w60", textKind: .span, texts: ["a"]))
        #expect(await MootAIWire.unit(for: encode, host: host) == .neuralEngine)
        #expect(await MootAIWire.answer(encode, host: host).errorCode == "modelOff")
        #expect(await MootAIWire.unit(for: encode, host: host) == nil)
        let classify = P.Request(protocolVersion: P.version, requestID: 4, classify: .init(packageID: "p", text: "t",
            labels: [], multiLabel: false, taskRecipe: "r", limit: 1, deadlineUnixMilliseconds: 0))
        #expect(await MootAIWire.answer(classify, host: host).runtimeFailure == "unsupportedPackage")
        // A shaped prompt no registered operation serves is off, and records no model.
        let shaped = P.Request(protocolVersion: P.version, requestID: 5, shapedPrompt: .object(["prompt": .string("p")]))
        #expect(await MootAIWire.answer(shaped, host: host).errorCode == "modelOff")
        #expect(MootAIWire.noSlot(encode, on: .gpu).errorCode == "noSlot")
        let states = await MootAIWire.decorate(healthy, host: host).loadState?.map { "\($0.model) \($0.state.rawValue)" }
        #expect(states == ["arctic-embed-s-w60 off"])
    }

    /// Rust twin: `mootai_wire::tests::backend_loader_returns_placement_on_reload`.
    /// The judge-template argument picks what the load records: nil lands on
    /// the GPU, "again" on the CPU. The second load catches a loader that
    /// returns its first load's placement; the third re-records the second's
    /// placement unchanged, which catches a loader that returns only what
    /// changed in `ModelPlacements.shared`.
    @Test("a backend reload returns the placement recorded by that load")
    func backendLoaderReturnsPlacementOnReload() async throws {
        let loader = MootAIWire.backendLoader { _, judge in
            ModelPlacements.shared.record(ModelPlacement(model: "own-load-reload", requestedUnit: .neuralEngine,
                unit: judge == nil ? .gpu : .cpu, fallbackReason: "neuralEngine: refused" + (judge.map { " \($0)" } ?? "")))
            return WireTestBackend()
        }
        let descriptor = try HostableDescriptor.make()
        let first = try await loader(descriptor, nil).placement
        let second = try await loader(descriptor, "again").placement
        let third = try await loader(descriptor, "again").placement
        #expect(first == HostedPlacement(unit: .gpu, fallbackReason: "neuralEngine: refused"))
        #expect(second == HostedPlacement(unit: .cpu, fallbackReason: "neuralEngine: refused again"))
        #expect(third == HostedPlacement(unit: .cpu, fallbackReason: "neuralEngine: refused again"))
    }

    /// Rust twin: `mootai_wire::tests::backend_loader_returns_own_concurrent_placement`.
    @Test("concurrent backend loads return their own placements")
    func backendLoaderReturnsOwnConcurrentPlacement() async throws {
        let started = WireTestLatch()
        let recorded = WireTestLatch()
        let loadA = MootAIWire.backendLoader { _, _ in
            await started.wait()
            ModelPlacements.shared.record(ModelPlacement(model: "own-load-concurrent-a", requestedUnit: .neuralEngine,
                unit: .gpu, fallbackReason: "neuralEngine: refused a"))
            await recorded.wait()
            return WireTestBackend()
        }
        let loadB = MootAIWire.backendLoader { _, _ in
            await started.wait()
            ModelPlacements.shared.record(ModelPlacement(model: "own-load-concurrent-b", requestedUnit: .neuralEngine,
                unit: .cpu, fallbackReason: "neuralEngine: refused b"))
            await recorded.wait()
            return WireTestBackend()
        }
        let descriptor = try HostableDescriptor.make()
        async let resultA = loadA(descriptor, nil)
        async let resultB = loadB(descriptor, nil)
        let (a, b) = try await (resultA, resultB)
        #expect(a.placement == HostedPlacement(unit: .gpu, fallbackReason: "neuralEngine: refused a"))
        #expect(b.placement == HostedPlacement(unit: .cpu, fallbackReason: "neuralEngine: refused b"))
    }

    @Test("a load that skipped a missing unit queues exactly that unit's compile on the given queue")
    func backendLoaderQueuesTheSkippedUnit() async throws {
        let queue = ModelCompileAheadQueue()
        let gate = RefusalGate()
        let loader = MootAIWire.backendLoader(queue: queue) { descriptor, _ in
            try await ModelComputeLadder.load(model: descriptor.packageID, preferring: .neuralEngine,
                                              recordingIn: ModelPlacements(), entry: { $0 == .neuralEngine ? .missing : .none }) { unit in
                if unit == .neuralEngine { await gate.wait() }
                return WireTestBackend()
            }.value
        }
        let descriptor = try HostableDescriptor.make()
        let placement = try await loader(descriptor, nil).placement
        #expect(placement == HostedPlacement(unit: .gpu, fallbackReason: "neural-engine: compiled entry missing; compiling ahead"))
        #expect(await queue.queued() == ["\(descriptor.packageID)@neural-engine"])
        await gate.open()
        await queue.whenIdle()
        #expect(await gate.didEnter())
    }

    @Test("an unload takes no slot, even for a package that runs on a unit")
    func anUnloadTakesNoSlot() async throws {
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in (WireTestBackend(), HostedPlacement(unit: .gpu)) }))
        let descriptor = try HostableDescriptor.make()
        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
        let classify = P.Request(protocolVersion: P.version, requestID: 1, classify: .init(packageID: descriptor.packageID,
            text: "t", labels: [], multiLabel: false, taskRecipe: "r", limit: 1, deadlineUnixMilliseconds: 0))
        #expect(await MootAIWire.unit(for: classify, host: host) == .gpu)
        let unload = P.Request(protocolVersion: P.version, requestID: 2, classifierUnload: .init(packageID: descriptor.packageID))
        #expect(await MootAIWire.unit(for: unload, host: host) == nil)
    }

    @Test("an engine refusal answers resourceDenied and leaves the package waiting")
    func anEngineRefusalLeavesThePackageWaiting() async throws {
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            throw ModelEngineRefusal(model: "m", reason: "no ANE resources")
        }))
        let load = P.Request(protocolVersion: P.version, requestID: 3,
                             classifierLoad: .init(descriptor: try HostableDescriptor.make(), judgeTemplateSHA256: nil))
        let answer = await MootAIWire.answer(load, host: host)
        #expect(answer.runtimeFailure == "resourceDenied")
        #expect(answer.errorCode == "waiting")
    }

    @Test("a dead encoder or scorer marks its failure dead", arguments: [
        (true, true), (true, false), (false, true), (false, false),
    ])
    func deadModelFailure(_ encode: Bool, _ dead: Bool) async {
        let host = ModelHost(loaders: ModelHostLoaders(
            spanEncoders: ["m": { _, _ in DeadWireEncoder(dead: dead) }],
            pairScorers: ["m": { _, _ in DeadWireScorer(dead: dead) }]))
        let request = encode
            ? P.Request(protocolVersion: P.version, requestID: 1,
                        encode: .init(model: "m", textKind: .span, texts: ["a"]))
            : P.Request(protocolVersion: P.version, requestID: 1,
                        score: .init(model: "m", query: "q", passages: ["a"]))
        let answer = await MootAIWire.answer(request, host: host)
        #expect(answer.error == "engine said no")
        #expect((answer.errorCode == "dead") == dead)
    }

    enum RunOperation: String, Sendable { case classify, generate }

    @Test("an engine refusal on a run drops the package and leaves it waiting",
          arguments: [RunOperation.classify, .generate])
    func anEngineRefusalOnARunDropsThePackageAndLeavesItWaiting(_ operation: RunOperation) async throws {
        let descriptor = try HostableDescriptor.make()
        let packageID = descriptor.packageID
        let backend = RefusingRunBackend(packageID: packageID)
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            (backend, HostedPlacement(unit: .neuralEngine))
        }))
        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
        let request: P.Request
        switch operation {
        case .classify:
            request = P.Request(protocolVersion: P.version, requestID: 1, classify: .init(packageID: packageID,
                text: "t", labels: [], multiLabel: false, taskRecipe: "r", limit: 1, deadlineUnixMilliseconds: 0))
        case .generate:
            request = P.Request(protocolVersion: P.version, requestID: 1, generate: .init(packageID: packageID,
                renderedInput: "x", maximumOutputTokens: 1, deadlineUnixMilliseconds: 0))
        }
        let answer = await MootAIWire.answer(request, host: host)
        #expect(answer.runtimeFailure == "resourceDenied")
        #expect(answer.errorCode == "waiting")
        #expect(await host.backend(packageID) == nil)
        #expect(await host.loadStates().first { $0.model == packageID }?.state == .waiting)
        #expect(await backend.unloadCalls() == 1)
    }

    @Test("a run on a waiting package carries no error code")
    func aRunOnAWaitingPackageCarriesNoErrorCode() async throws {
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            throw ModelEngineRefusal(model: "m", reason: "no ANE resources")
        }))
        let descriptor = try HostableDescriptor.make()
        let load = P.Request(protocolVersion: P.version, requestID: 1,
            classifierLoad: .init(descriptor: descriptor, judgeTemplateSHA256: nil))
        _ = await MootAIWire.answer(load, host: host)
        #expect(await host.loadStates().first { $0.model == descriptor.packageID }?.state == .waiting)
        let classify = P.Request(protocolVersion: P.version, requestID: 2, classify: .init(packageID: descriptor.packageID,
            text: "t", labels: [], multiLabel: false, taskRecipe: "r", limit: 1, deadlineUnixMilliseconds: 0))
        let answer = await MootAIWire.answer(classify, host: host)
        #expect(answer.runtimeFailure == "unsupportedPackage")
        #expect(answer.errorCode == nil)
    }

    @Test("a classifier load refused on identity takes no slot", arguments: [
        ("fresh refused", false), ("running refused", false), ("fresh valid", true),
    ])
    func aClassifierLoadRefusedOnIdentityTakesNoSlot(_ scenario: String, _ takesSlot: Bool) async throws {
        let decoder = JSONDecoder()
        let golden = ClassifierWireGolden.descriptor
        let original = try decoder.decode(ModelPackageDescriptor.self, from: Data(golden.utf8))
        let validJSON = golden.replacingOccurrences(of: "\"packageID\":\"p\"",
                                                    with: "\"packageID\":\"\(try original.derivedPackageID())\"")
        let valid = try decoder.decode(ModelPackageDescriptor.self, from: Data(validJSON.utf8))
        let invalidJSON = validJSON.replacingOccurrences(of: "/m/member_manifest.json", with: "member_manifest.json")
        let invalid = try decoder.decode(ModelPackageDescriptor.self, from: Data(invalidJSON.utf8))
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in (WireTestBackend(), HostedPlacement(unit: .gpu)) }))
        if scenario == "running refused" {
            let load = P.Request(protocolVersion: P.version, requestID: 1,
                                 classifierLoad: .init(descriptor: valid, judgeTemplateSHA256: nil))
            try #require(await MootAIWire.answer(load, host: host).acknowledgedPackageID == valid.packageID)
        }
        let request = P.Request(protocolVersion: P.version, requestID: 2,
                                classifierLoad: .init(descriptor: scenario == "fresh valid" ? valid : invalid, judgeTemplateSHA256: nil))
        #expect((await MootAIWire.unit(for: request, host: host) != nil) == takesSlot)
        if !takesSlot {
            let answer = await MootAIWire.answer(request, host: host)
            #expect(answer.runtimeFailure == "unsupportedPackage")
            #expect(answer.error == "unsupportedPackage")
            #expect(answer.errorCode == nil)
        }
    }

    @Test("a fresh classifier load refused on identity is recorded off")
    func aFreshClassifierLoadRefusedOnIdentityIsRecordedOff() async throws {
        let loads = WireLoadCounter()
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            await loads.increment()
            return (WireTestBackend(), HostedPlacement(unit: .gpu))
        }))
        let descriptor = try JSONDecoder().decode(ModelPackageDescriptor.self, from: Data(ClassifierWireGolden.descriptor.utf8))
        let request = P.Request(protocolVersion: P.version, requestID: 42,
            classifierLoad: .init(descriptor: descriptor, judgeTemplateSHA256: nil))
        let answer = await MootAIWire.answer(request, host: host)
        #expect(answer.runtimeFailure == "unsupportedPackage")
        #expect(answer.errorCode == nil)
        #expect(await loads.count == 0)
        #expect(await host.loadStates().first { $0.model == descriptor.packageID }?.state == .off)
    }

    @Test("a load of a package no loader serves is refused as unsupportedPackage, and the package is off")
    func aPackageNoLoaderServesIsUnsupported() async throws {
        let host = ModelHost(loaders: ModelHostLoaders())
        let load = P.Request(protocolVersion: P.version, requestID: 3,
                             classifierLoad: .init(descriptor: try HostableDescriptor.make(), judgeTemplateSHA256: nil))
        let answer = await MootAIWire.answer(load, host: host)
        #expect(answer.runtimeFailure == "unsupportedPackage")
        #expect(answer.errorCode == "modelOff")
    }
}

/// A meeting point for exactly two parties: the first `wait` suspends until
/// the second arrives, then both go on. It serves two callers only: a third
/// would resume the first continuation again, which traps.
private actor WireTestLatch {
    private var first: CheckedContinuation<Void, Never>?

    func wait() async {
        if let first {
            first.resume()
        } else {
            await withCheckedContinuation { first = $0 }
        }
    }
}

private struct WireTestBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.unsupportedPackage }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.unsupportedPackage }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}
