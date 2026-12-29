#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CorpusKitProviders
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Synchronization

extension MootAICommand {
    /// The Tiny extractor's options, after `--`: what the parent's
    /// `CoreAINuExtractWorkerConfiguration.workerArguments` writes.
    struct NuExtract: ParsableArguments {
        @Option(name: .customLong("asset"), help: "The Tiny's Core AI asset.")
        var assetPath: String

        @Option(name: .customLong("tokenizer"), help: "The Tiny's tokenizer.json.")
        var tokenizerPath: String

        @Option(name: .customLong("model-version"), help: "The model revision the extractor reports.")
        var modelVersion: String

        @Option(name: .customLong("engine"), help: "The NuExtract engine.")
        var engine: String = "tiny"

        @Option(name: .customLong("maximum-input-characters"), help: "The longest source text accepted.")
        var maximumInputCharacters: Int = 12_000

        @Option(name: .customLong("maximum-facts"), help: "The most facts kept from one source.")
        var maximumFacts: Int = 16

        @Option(name: .customLong("maximum-new-tokens"), help: "The generation bound.")
        var maximumNewTokens: Int = 1_024

        /// The package's export receipt shape, handed over by the parent; this
        /// process never reads the receipt file.
        @Option(name: .customLong("prefill-tokens"), help: "The export receipt's prefill shape.")
        var prefillTokens: Int

        /// The unit the Tiny prefers (`neural-engine`, `gpu` or `cpu`), handed
        /// over by the parent from `fact_extraction.extractor_unit`; the compute
        /// ladder moves down from it. Absent is the GPU.
        @Option(name: .customLong("extractor-unit"), help: "The unit the Tiny prefers: neural-engine, gpu or cpu.")
        var extractorUnit: String = "gpu"

        init() {}

        /// The engine configuration these options name.
        ///
        /// - Throws: `ValidationError` for an unknown engine or unit; the
        ///   configuration's own error for an unusable asset, tokenizer or bound.
        func engineConfiguration() throws -> CoreAINuExtractWorkerConfiguration {
            guard let kind = CoreAINuExtractEngineKind(rawValue: engine) else {
                throw ValidationError("unsupported NuExtract engine")
            }
            guard let unit = CoreAINuExtractWorkerConfiguration.preferredUnit(named: extractorUnit) else {
                throw ValidationError("unsupported extractor unit")
            }
            return try CoreAINuExtractWorkerConfiguration(
                assetURL: URL(fileURLWithPath: assetPath),
                tokenizerURL: URL(fileURLWithPath: tokenizerPath),
                modelVersion: modelVersion,
                prefillTokens: prefillTokens,
                engine: kind,
                maximumInputCharacters: maximumInputCharacters,
                maximumFactsPerSource: maximumFacts,
                maximumNewTokens: maximumNewTokens,
                preferredUnit: unit)
        }
    }
}
#endif
