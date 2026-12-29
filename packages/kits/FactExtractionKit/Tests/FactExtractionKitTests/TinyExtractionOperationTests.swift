#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

/// The Tiny extractor's operation over a `ModelHost` whose engine is a
/// scripted stand-in, held where the operation's own engine would be.
@Suite struct TinyExtractionOperationTests {
    private static func configuration() throws -> CoreAINuExtractWorkerConfiguration {
        try CoreAINuExtractWorkerConfiguration(assetURL: URL(fileURLWithPath: "/tiny.aimodel"),
            tokenizerURL: URL(fileURLWithPath: "/tokenizer.json"), modelVersion: "v", prefillTokens: 64)
    }
    private static let spec = FactExtractorModelSpec(providerID: "scripted", modelID: "m", modelVersion: "v",
        schemaVersion: "kgfact-extraction-v1", extractorKind: .specializedModel, maximumInputCharacters: 100,
        maximumFactsPerSource: 4)

    /// A host holding a stand-in engine that answers `run`, with `placements`
    /// as the record its load wrote.
    private static func host(placements: ModelPlacements = ModelPlacements(),
                             run: @escaping @Sendable (FactExtractionRequest) async throws -> FactExtractionResponse)
        async throws -> ModelHost {
        let host = ModelHost(loaders: ModelHostLoaders())
        _ = try await host.hostedModel(TinyExtractionOperation.model) {
            TinyHostedEngine(extractor: CoreAINuExtractInlineFactExtractor(spec: spec, run: run), placements: placements)
        }
        return host
    }

    private static func extraction(_ id: UInt64) throws -> MootAIProtocol.Request {
        .init(protocolVersion: 6, requestID: id, extraction: try MootAIPayload(encoding: FactExtractionRequest(
            sourceID: "s", sourceDigest: "d", sourceText: "Ada", eligibleSourceSpans: [], maximumFacts: 2)))
    }

    private static func answer(_ request: MootAIProtocol.Request, _ host: ModelHost) async throws
        -> MootAIProtocol.Response {
        await TinyExtractionOperation.operation(extractor: try configuration()).answer(request, host)
    }

    @Test("with no extractor a request is refused modelOff and the model is off")
    func noExtractorIsModelOff() async throws {
        let host = ModelHost(loaders: ModelHostLoaders())
        let response = await TinyExtractionOperation.operation(extractor: nil).answer(try Self.extraction(1), host)
        #expect(response.error == "mootai hosts no NuExtract engine" && response.errorCode == "modelOff")
        #expect(await host.loadStates().map(\.state) == [.off])
    }

    @Test("an extraction is answered with the engine's result, and its load's placement is the host's, once")
    func extractionCarriesThePlacement() async throws {
        let placements = ModelPlacements()
        let host = try await Self.host(placements: placements) { request in
            FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: "scripted", modelID: "m",
                                   modelVersion: "v", schemaVersion: "kgfact-extraction-v1", candidates: [])
        }
        let placement = ModelPlacement(model: "tiny", requestedUnit: .gpu, unit: .cpu, fallbackReason: "gpu: no device")
        placements.record(placement)
        let response = try await Self.answer(try Self.extraction(7), host)
        #expect(response.requestID == 7 && response.error == nil)
        #expect(try response.result?.decode(FactExtractionResponse.self).sourceDigest == "d")
        #expect(await host.loadStates() == [ModelLoadStatus(model: "nuextract", state: .runningLower, unit: .cpu,
                                                             reason: "gpu: no device")])
        #expect(ModelPlacements.shared.all().contains(placement))
        #expect(placements.takeUnsent().isEmpty)
    }

    @Test("a shaped prompt with a zero bound, or a payload that is no request, is refused as invalid",
          arguments: [#"{"prompt":"p","maximumInputTokens":64,"maximumChunks":0,"maximumFacts":4}"#,
                      #"{"prompt":"","maximumInputTokens":64,"maximumChunks":1,"maximumFacts":4}"#,
                      #"{"prompt":"p"}"#])
    func malformedShapedPromptsAreInvalid(_ payload: String) async throws {
        let host = try await Self.host { _ in throw FactExtractionError.inferenceFailed("not reached") }
        let shaped = try JSONDecoder().decode(MootAIPayload.self, from: Data(payload.utf8))
        let response = try await Self.answer(.init(protocolVersion: 6, requestID: 3, shapedPrompt: shaped), host)
        #expect(response.errorCode == "invalidRequest")
    }

    @Test("load failures and run refusals record their state, while cancellation and other run failures do not", arguments: [
        ("asset mismatch", RuntimeFailure.assetMismatch as (any Error)?,
         [ModelLoadStatus(model: "nuextract", state: .off, reason: "assetMismatch")], "modelOff" as String?),
        ("compiled entry missing", nil as (any Error)?,
         [ModelLoadStatus(model: "nuextract", state: .waiting, reason: "compiled entry missing; compiling ahead")],
         "waiting" as String?),
        ("uncaptured missing entry", nil as (any Error)?,
         [ModelLoadStatus(model: "nuextract", state: .off, reason: "assetMismatch")], "modelOff" as String?),
        ("captured cpu asset failure", RuntimeFailure.assetMismatch as (any Error)?,
         [ModelLoadStatus(model: "nuextract", state: .off, reason: "assetMismatch")], "modelOff" as String?),
        ("captured cpu runtime failure", RuntimeFailure.inferenceFailed as (any Error)?,
         [ModelLoadStatus(model: "nuextract", state: .waiting,
                          reason: "gpu: compiled entry missing; compiling ahead; cpu: inferenceFailed")], "waiting" as String?),
        ("engine refusal", ModelEngineRefusal(model: "tiny", reason: "no ANE resources") as (any Error)?,
         [ModelLoadStatus(model: "nuextract", state: .waiting,
                          reason: "no ANE resources; restart mootai with --gpu-first \"tiny\"")], "waiting" as String?),
        ("cancellation", CancellationError() as (any Error)?, [], nil as String?),
        ("run failure", nil as (any Error)?, [], "needsSubdivision" as String?),
        ("run refusal", nil as (any Error)?,
         [ModelLoadStatus(model: "nuextract", state: .waiting,
                          reason: "no ANE resources; restart mootai with --gpu-first \"tiny\"")], "waiting" as String?),
    ])
    func loadAndRunFailures(_ name: String, _ failure: (any Error)?, _ expectedStates: [ModelLoadStatus],
                            _ expectedCode: String?) async throws {
        let host = ModelHost(loaders: ModelHostLoaders())
        let configuration = try Self.configuration()
        let claim = CoreAITinyLoadClaim()
        let walk = name.hasPrefix("captured") || name == "compiled entry missing" || name == "uncaptured missing entry"
        _ = try await host.hostedModel(TinyExtractionOperation.model) {
            TinyHostedEngine(extractor: CoreAINuExtractInlineFactExtractor(configuration: configuration,
                aroundLoad: nil, placements: ModelPlacements(), claim: claim, load: { config, placements in
                    if let failure, !walk { throw failure }
                    if walk {
                        let result: (value: CoreAINuExtractRuntime, placement: ModelPlacement) =
                            try await ModelComputeLadder.load(model: "nuextract", preferring: .gpu,
                                recordingIn: placements, entry: { unit in
                                    name == "compiled entry missing" || unit == .gpu ? .missing : .inPlace
                                }) { _ in throw failure ?? RuntimeFailure.assetMismatch }
                        return result.value
                    }
                    return CoreAINuExtractRuntime(spec: config.spec, generate: { _, _ in
                        if name == "run refusal" { throw ModelEngineRefusal(model: "tiny", reason: "no ANE resources") }
                        throw FactExtractionError.needsSubdivision("long")
                    })
                }), placements: ModelPlacements(), compileAhead: walk && name != "uncaptured missing entry"
                    ? TinyCompileAhead(configuration: configuration, queue: ModelCompileAheadQueue(), claim: claim,
                        load: { config, _ in CoreAINuExtractRuntime(spec: config.spec, generate: { _, _ in "raw" }) })
                    : nil)
        }
        let shaped = try JSONDecoder().decode(MootAIPayload.self, from: Data(
            #"{"prompt":"p","maximumInputTokens":64,"maximumChunks":1,"maximumFacts":4}"#.utf8))
        let response = try await Self.answer(.init(protocolVersion: 6, requestID: 4, shapedPrompt: shaped), host)
        #expect(await host.loadStates() == expectedStates, "\(name)")
        if let expectedCode { #expect(response.errorCode == expectedCode, "\(name)") }
    }

    @Test("an uncaptured missing gpu entry falls to cpu with its reason, answers, and queues no compile")
    func uncapturedMissingEntryFallsToCPU() async throws {
        let host = ModelHost(loaders: ModelHostLoaders())
        let configuration = try Self.configuration()
        let placements = ModelPlacements()
        _ = try await host.hostedModel(TinyExtractionOperation.model) {
            TinyHostedEngine(extractor: CoreAINuExtractInlineFactExtractor(configuration: configuration,
                aroundLoad: nil, placements: placements, claim: CoreAITinyLoadClaim(), load: { config, placements in
                    try await ModelComputeLadder.load(model: "nuextract", preferring: .gpu, recordingIn: placements,
                        entry: { $0 == .gpu ? .missing : .inPlace }) { _ in
                            CoreAINuExtractRuntime(spec: config.spec, generate: { _, _ in "raw" })
                        }.value
                }), placements: placements, compileAhead: nil)
        }
        let shaped = try JSONDecoder().decode(MootAIPayload.self, from: Data(
            #"{"prompt":"p","maximumInputTokens":64,"maximumChunks":1,"maximumFacts":4}"#.utf8))
        let response = try await Self.answer(.init(protocolVersion: 6, requestID: 6, shapedPrompt: shaped), host)
        #expect(response.error == nil && response.rawOutput == "raw")
        #expect(await host.loadStates() == [ModelLoadStatus(model: "nuextract", state: .runningLower, unit: .cpu,
            reason: "gpu: compiled entry missing; not compiled at use")])
        #expect(await ModelCompileAheadQueue.shared.holdsJob(for: TinyExtractionOperation.model) == false)
    }

    @Test("a held claim answers waiting with no runtime failure, records no load and stays held; once released it loads")
    func aHeldLoadClaimAnswersWaiting() async throws {
        let claim = CoreAITinyLoadClaim()
        let host = ModelHost(loaders: ModelHostLoaders())
        _ = try await host.hostedModel(TinyExtractionOperation.model) {
            TinyHostedEngine(extractor: CoreAINuExtractInlineFactExtractor(configuration: try Self.configuration(),
                aroundLoad: nil, placements: ModelPlacements(), claim: claim,
                load: { config, _ in CoreAINuExtractRuntime(spec: config.spec, generate: { _, _ in "raw" }) }),
                placements: ModelPlacements())
        }
        let shaped = try JSONDecoder().decode(MootAIPayload.self, from: Data(
            #"{"prompt":"p","maximumInputTokens":64,"maximumChunks":1,"maximumFacts":4}"#.utf8))
        let request = MootAIProtocol.Request(protocolVersion: 6, requestID: 5, shapedPrompt: shaped)
        try claim.claim()
        let held = try await Self.answer(request, host)
        #expect(held.errorCode == "waiting")
        #expect(held.runtimeFailure == nil)
        #expect(await host.loadStates() == [])
        #expect((try? claim.claim()) == nil)
        claim.release()
        let loaded = try await Self.answer(request, host)
        #expect(loaded.error == nil && loaded.rawOutput == "raw")
        #expect((try? claim.claim()) == nil)
    }
}
#endif
