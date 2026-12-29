import Foundation
import Testing
import CorpusKit
import ModelRuntimeKit
import ModelRuntimeKitProviders
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension EngineLoadPolicyTests {
    static let ladderRows: [LadderRow] = [
        LadderRow(name: "fall-back: two transient engine tries, then the engine loads", rule: .fallBack,
                  faults: [.neuralEngine: [.transient, .transient]],
                  attempts: [.neuralEngine, .neuralEngine, .neuralEngine], end: .placed(.neuralEngine), notes: 0),
        LadderRow(name: "fall-back: every engine try transient, the GPU loads with the engine's reason", rule: .fallBack,
                  faults: [.neuralEngine: [.transient, .transient, .transient]],
                  attempts: [.neuralEngine, .neuralEngine, .neuralEngine, .gpu],
                  end: .placed(.fallback(.gpu, reason: "neural-engine: " + code54)), notes: 0),
        LadderRow(name: "fall-back: every unit transient, one walk, then the load fails", rule: .fallBack,
                  faults: [.neuralEngine: [.transient, .transient, .transient],
                           .gpu: [.transient, .transient, .transient], .cpu: [.transient, .transient, .transient]],
                  attempts: [.neuralEngine, .neuralEngine, .neuralEngine, .gpu, .cpu],
                  end: .threw(.loadFailed("encoder.aimodel: " + code54)), notes: 0),
        LadderRow(name: "wait: every engine try transient ends the load, noted once", rule: .wait,
                  faults: [.neuralEngine: [.transient, .transient, .transient]],
                  attempts: [.neuralEngine, .neuralEngine, .neuralEngine], end: .threw(.engineRefused(code54)), notes: 1),
        LadderRow(name: "wait: every engine try a kernel refusal ends the load, noted once", rule: .wait,
                  faults: [.neuralEngine: [.kernel, .kernel, .kernel]],
                  attempts: [.neuralEngine, .neuralEngine, .neuralEngine],
                  end: .threw(.engineRefused(kernelError)), notes: 1),
        LadderRow(name: "fall-back: every engine try a kernel refusal, the GPU loads with the engine's reason", rule: .fallBack,
                  faults: [.neuralEngine: [.kernel, .kernel, .kernel]],
                  attempts: [.neuralEngine, .neuralEngine, .neuralEngine, .gpu],
                  end: .placed(.fallback(.gpu, reason: "neural-engine: " + kernelError)), notes: 0),
        LadderRow(name: "wait: a broken engine asset is no refusal, not retried, and walks to the GPU", rule: .wait,
                  faults: [.neuralEngine: [.broken]], attempts: [.neuralEngine, .gpu],
                  end: .placed(.fallback(.gpu, reason: "neural-engine: malformed asset")), notes: 0),
    ]

    @Test("a load's opens follow the spec ladder: only the engine rung is retried, in one walk", arguments: ladderRows)
    func loadOpensFollowTheLadder(_ row: LadderRow) async throws {
        let log = AttemptLog()
        let notes = NoteCount()
        var loading = policy(backoff: [.zero, .zero])
        loading.refusalRule = row.rule
        loading.noteRefusal = { notes.add() }
        let url = try asset()
        let end: LadderEnd
        do {
            let (_, placement) = try await loading.load([url], modelID: "m", requesting: .neuralEngine) { unit -> Int in
                await log.record(unit)
                let faults = row.faults[unit] ?? []
                let index = await log.attempts.filter { $0 == unit }.count - 1
                guard index < faults.count else { return 1 }
                switch faults[index] {
                case .transient: throw TransientRefusal()
                case .broken: throw BrokenAsset()
                case .kernel: throw KernelRefusal()
                }
            }
            end = .placed(placement)
        } catch let error as EncoderError {
            end = .threw(error)
        }
        #expect(await log.attempts == row.attempts)
        #expect(end == row.end)
        #expect(notes.value == row.notes)
    }

    @Test("the live policy waits 0.5 s, then 1.5 s, between engine tries: three tries over two seconds")
    func liveEngineRetryDelays() {
        #expect(EngineLoadPolicy.live.backoff == [.milliseconds(500), .milliseconds(1500)])
    }

    @Test("GPU only: one GPU attempt, no engine attempt, and the reason names the switch")
    func gpuOnlySkipsTheEngine() async throws {
        let log = AttemptLog()
        var gpu = policy()
        gpu.gpuOnly = true
        let (value, placement) = try await gpu.load([try asset()], modelID: "m", requesting: .neuralEngine) {
            unit -> String in
            await log.record(unit)
            return "gpu model"
        }
        #expect(value == "gpu model")
        #expect(placement == .fallback(.gpu, reason: "MOOTX01_ENCODER_UNIT=gpu"))
        #expect(await log.attempts == [.gpu])
    }

    @Test("a function load that throws fails the engine rung and the load walks to the GPU")
    func throwingFunctionLoadWalksToTheGPU() async throws {
        let log = AttemptLog()
        let (value, placement) = try await policy().load([try asset()], modelID: "m", requesting: .neuralEngine) {
            unit -> String in
            await log.record(unit)
            if unit == .neuralEngine {
                _ = try CoreAIEntrypointModel.validatedFunction(
                    named: "r1_l8", inputNames: ["input_ids"], outputName: "embeddings",
                    lookup: { _ in throw NSError(domain: "com.apple.CoreAI", code: 7) })
            }
            return "gpu"
        }
        #expect(value == "gpu")
        #expect(await log.attempts == [.neuralEngine, .gpu])
        #expect(placement.unit == .gpu)
        #expect(placement.fallbackReason?.hasPrefix("neural-engine: Error Domain=com.apple.CoreAI Code=7") == true)
    }

    @Test("under a compile-ahead pin an unreadable main.hash is compiled, not reported as nothing to compile")
    func pinnedUnreadableHashIsCompiled() async throws {
        let url = try asset()
        try Data(count: 31).write(to: url.appendingPathComponent("main.hash"))
        let log = AttemptLog()
        let loading = policy()
        let loaders = ModelHostLoaders(spanEncoders: ["m": { model, _ in
            try await loading.load([url], modelID: model, requesting: .neuralEngine) {
                unit -> any HostedSpanEncoder in
                await log.record(unit)
                return CorpusKitHosting.HostedEncoder(model: model, encoder: IdleEncoder())
            }.0
        }])
        let compiles = await ModelCompileAhead.compile(model: "m", loaders: loaders, units: [.neuralEngine],
                                                       announce: { _, _ in })
        #expect(compiles == [ModelUnitCompile(model: "m", unit: .neuralEngine, outcome: .compiled)])
        #expect(await log.attempts == [.neuralEngine])
    }

    @Test("a load with no rung to run on, its asset absent, is the model unavailable, naming the model",
          arguments: AbsentAsset.allCases)
    func absentAssetIsModelUnavailable(_ absent: AbsentAsset) async throws {
        let log = AttemptLog()
        let assets = switch absent {
        case .noAssets: [URL]()
        case .noFileAtURL: [TestScratch.directory.appendingPathComponent("absent.aimodel")]
        }
        let error = await #expect(throws: EncoderError.self) {
            _ = try await policy().load(assets, modelID: "m", requesting: .neuralEngine) { unit -> Int in
                await log.record(unit)
                return 1
            }
        }
        #expect(error == .modelUnavailable("m: unavailableBackend"))
        #expect(await log.attempts.isEmpty)
    }

    @Test("a walk that ends with no rung is the model unavailable, naming the model")
    func noRungIsModelUnavailable() async throws {
        let url = try asset()
        let error = await #expect(throws: EncoderError.self) {
            _ = try await policy().load([url], modelID: "m", requesting: .cpu) { _ -> Int in
                throw ModelComputeLadder.NoRung(reason: "cpu: no rung")
            }
        }
        #expect(error == .modelUnavailable("m: cpu: no rung"))
    }

    @Test("outside a capture a skipped engine and failed GPU and CPU rungs rethrow the CPU's error as a load failure")
    func failedRungsOutsideACaptureRethrowTheLastError() async throws {
        let log = AttemptLog()
        let url = try asset(hashed: true)
        let policy = policy()
        try makeEntryDirectory(for: url, under: policy.cacheRoot)
        await #expect(throws: EncoderError.loadFailed("encoder.aimodel: inferenceFailed")) {
            try await CoreAIModelLoad.$unitEntryReader.withValue({ _, unit in unit == .gpu }) {
                _ = try await policy.load([url], modelID: "m", requesting: .neuralEngine) { unit -> Int in
                    await log.record(unit)
                    if unit == .gpu { throw BrokenAsset() }
                    throw RuntimeFailure.inferenceFailed
                }
            }
        }
        #expect(await log.attempts == [.gpu, .cpu])
    }

    @Test("outside a capture a skipped engine and GPU and CPU rungs with no backend are the model unavailable")
    func unavailableRungsOutsideACaptureAreModelUnavailable() async throws {
        let log = AttemptLog()
        let url = try asset(hashed: true)
        let policy = policy()
        try makeEntryDirectory(for: url, under: policy.cacheRoot)
        let error = await #expect(throws: EncoderError.self) {
            try await CoreAIModelLoad.$unitEntryReader.withValue({ _, unit in unit == .gpu }) {
                _ = try await policy.load([url], modelID: "m", requesting: .neuralEngine) { unit -> Int in
                    await log.record(unit)
                    throw RuntimeFailure.unavailableBackend
                }
            }
        }
        guard case .modelUnavailable(let text)? = error else {
            Issue.record("expected modelUnavailable, got \(String(describing: error))")
            return
        }
        #expect(text == "m: unavailableBackend")
        #expect(await log.attempts == [.gpu, .cpu])
    }

    @Test("a pinned GPU compile of a model that asked for the engine records why it is off the engine")
    func pinnedGPUCompileRecordsItsReason() async throws {
        let url = try asset()
        try Data(count: 31).write(to: url.appendingPathComponent("main.hash"))
        let log = AttemptLog()
        let box = PlacementBox()
        let loading = policy()
        let compiles = await ModelCompileAhead.compile(model: "m", units: [.gpu], announce: { _, _ in }) { _ in
            let (_, placement) = try await loading.load([url], modelID: "m", requesting: .neuralEngine) { unit -> Int in
                await log.record(unit)
                return 1
            }
            await box.put(placement)
        }
        #expect(compiles == [ModelUnitCompile(model: "m", unit: .gpu, outcome: .compiled)])
        #expect(await log.attempts == [.gpu])
        #expect(await box.placement == .fallback(.gpu, reason: "neural-engine: pinned compile of gpu"))
    }

    @Test("a compile-ahead wait thrown by every unit reaches the caller raw, after one walk down the ladder")
    func compileAheadWaitingPassesThroughUnmapped() async throws {
        let waiting = try #require(await ladderWaiting())
        let log = AttemptLog()
        await #expect(throws: waiting) {
            _ = try await policy().load([try asset()], modelID: "m", requesting: .neuralEngine) { unit -> Int in
                await log.record(unit)
                throw waiting
            }
        }
        #expect(await log.attempts == [.neuralEngine, .gpu, .cpu])
    }
}
