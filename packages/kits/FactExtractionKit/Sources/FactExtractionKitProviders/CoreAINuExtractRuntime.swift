#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit

actor CoreAINuExtractRuntime {
    let spec: FactExtractorModelSpec
    private let generate: @Sendable (String, FactWorkBudget) async throws -> String

    init(configuration: CoreAINuExtractWorkerConfiguration, placements: ModelPlacements) async throws {
        spec = configuration.spec
        let engine = try await CoreAINuExtractEngine(assetURL: configuration.assetURL,
            tokenizerURL: configuration.tokenizerURL, maximumNewTokens: configuration.maximumNewTokens,
            prefillTokens: configuration.prefillTokens, preferredUnit: configuration.preferredUnit,
            placements: placements)
        generate = { prompt, budget in try await engine.generate(prompt, budget: budget) }
    }

    init(spec: FactExtractorModelSpec, generate: @escaping @Sendable (String, FactWorkBudget) async throws -> String) {
        self.spec = spec
        self.generate = generate
    }

    func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String {
        try await generate(prompt, budget)
    }

    func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
        guard request.maximumFacts > 0, request.maximumFacts <= spec.maximumFactsPerSource,
              request.sourceText.unicodeScalars.count <= spec.maximumInputCharacters else {
            throw FactExtractionError.invalidRequest("request exceeds the configured NuExtract recipe")
        }
        let raw = try await generate(NuExtractFactCodec.prompt(for: request),
            FactWorkBudget(maximumInputTokens: 8192, maximumChunks: 1, maximumFacts: request.maximumFacts))
        return try NuExtractFactCodec.response(from: raw, request: request, spec: spec)
    }
}
#endif
