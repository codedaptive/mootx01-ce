#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// The Tiny extractor's bench workload in the mootai child (ModelRuntimeKit
/// `ModelBench`).
public enum TinyExtractionBench {
    /// The input bound of every bench prompt, in tokens (both ports).
    public static let benchPromptTokens = 2_048

    public static func benchExtraction(host: ModelHost, extractor: CoreAINuExtractWorkerConfiguration, prompts: [String],
                                       repeats: Int, now: @Sendable () -> ContinuousClock.Instant,
                                       minimumSeconds: Double = 0,
                                       afterLoad: () async -> Void = {}) async -> ModelBenchReport {
        let budget = FactWorkBudget(maximumInputTokens: benchPromptTokens, maximumChunks: 1,
                                    maximumFacts: extractor.maximumFactsPerSource, deadlineUnixMilliseconds: nil)
        return await ModelBench.run(model: TinyExtractionOperation.model, kind: "nuextract", inputs: prompts.count,
                                    repeats: repeats, host: host, now: now, minimumSeconds: minimumSeconds, afterLoad: afterLoad, first: {
            let engine = try await TinyHostedEngine.hosted(on: host, configuration: extractor)
            try await engine.loaded(on: host)
            _ = try await engine.recording(on: host) { try await $0.generatePrompt(prompts[0], budget: budget) }
        }, item: { index in
            let engine = try await TinyHostedEngine.hosted(on: host, configuration: extractor)
            _ = try await engine.extractor.generatePrompt(prompts[index], budget: budget)
        })
    }
}
#endif
