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
    /// The models a `mootai` process hosts, from its options.
    struct Hosting: ParsableArguments {
        @Option(name: .customLong("span-encoder"), help: "The Arctic span encoder's model directory.")
        var spanEncoder: String?

        @Option(name: .customLong("pair-scorer"), help: "The MiniLM pair scorer's model directory.")
        var pairScorer: String?

        @Option(name: .customLong("gpu-first"),
                help: "A model to start GPU-first (repeatable): an encoder or scorer id, or a fact model's load label.")
        var gpuFirst: [String] = []

        @Option(name: .customLong("start-unit"), help: "The compute unit hosted models start on: gpu or cpu.")
        var startUnit: String?

        var startComputeUnit: ModelComputeUnit? {
            startUnit.flatMap(ModelComputeUnit.init(rawValue:))
        }

        func validate() throws {
            guard let startUnit, ![ModelComputeUnit.gpu, .cpu].contains(startComputeUnit) else { return }
            throw ValidationError("--start-unit takes gpu or cpu, not \(startUnit).")
        }

        func host(extractor: CoreAINuExtractWorkerConfiguration?,
                  queue: ModelCompileAheadQueue = .shared) -> ModelHost {
            ModelHost.adoptProcessRules(gpuFirst: Set(gpuFirst))
            ModelHost.adoptStartUnit(startComputeUnit)
            let host = ModelHost(loaders: MootAICommand.loaders(extractor: extractor,
                                                                spanEncoder: spanEncoder.map { URL(fileURLWithPath: $0) },
                                                                pairScorer: pairScorer.map { URL(fileURLWithPath: $0) }))
            host.recheckingAfterCompiles(on: queue)
            return host
        }
    }
}
#endif
