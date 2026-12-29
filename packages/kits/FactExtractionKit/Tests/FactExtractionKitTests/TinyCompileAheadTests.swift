#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

@Suite struct TinyCompileAheadTests {
    @Test("a load's missing units are compiled ahead, after it returns or throws",
          arguments: [([ModelComputeUnit.neuralEngine], false, 1, [ModelComputeUnit.neuralEngine]),
                      ([], false, 0, []), ([.neuralEngine], true, 1, [.neuralEngine])])
    func capturing(notes: [ModelComputeUnit], fails: Bool, compiles: Int, pinned: [ModelComputeUnit]) async throws {
        let queue = ModelCompileAheadQueue()
        let pins = Log<ModelComputeUnit?>(), hooked = Log<Compiled>()
        queue.onCompiled { hooked.add(Compiled(model: $0, unit: $1, compiles: $2)) }
        let engine = TinyHostedEngine(extractor: CoreAINuExtractInlineFactExtractor(spec: Self.spec) { request in
            notes.forEach(ModelCompileAhead.noteMissing)
            if fails { throw Boom() }
            return FactExtractionResponse(sourceDigest: request.sourceDigest, providerID: "scripted", modelID: "m",
                                          modelVersion: "v", schemaVersion: "kgfact-extraction-v1", candidates: [])
        }, placements: ModelPlacements(), compileAhead: try Self.ahead(queue, CoreAITinyLoadClaim(), pins))
        let request = FactExtractionRequest(sourceID: "s", sourceDigest: "d", sourceText: "Ada",
                                            eligibleSourceSpans: [], maximumFacts: 2)
        var thrown: (any Error)?
        do {
            _ = try await engine.recording(on: ModelHost(loaders: ModelHostLoaders())) { try await $0.extract(request) }
        } catch { thrown = error }
        await queue.whenIdle()
        #expect((thrown is Boom) == fails)
        #expect(hooked.all == Array(repeating: Compiled(model: "nuextract", unit: .neuralEngine, compiles: [
            ModelUnitCompile(model: "nuextract", unit: .neuralEngine, outcome: .compiled)]), count: compiles))
        #expect(pins.all == pinned)
    }

    @Test("a compile loads once on the pinned unit and frees the claim, or fails resourceDenied while a live Tiny holds it",
          arguments: [(false, ModelUnitCompile.Outcome.compiled, [ModelComputeUnit.neuralEngine], false),
                      (true, .failed("resourceDenied"), [], true)])
    func compile(taken: Bool, outcome: ModelUnitCompile.Outcome, pinned: [ModelComputeUnit], heldAfter: Bool)
        async throws {
        let claim = CoreAITinyLoadClaim(), pins = Log<ModelComputeUnit?>()
        if taken { try claim.claim() }
        let compiles = try await Self.ahead(ModelCompileAheadQueue(), claim, pins).compile([.neuralEngine])
        #expect(compiles == [ModelUnitCompile(model: "nuextract", unit: .neuralEngine, outcome: outcome)])
        #expect(pins.all == pinned)
        #expect(((try? claim.claim()) == nil) == heldAfter)
    }
}
#endif
