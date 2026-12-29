#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CorpusKitProviders
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Synchronization

extension MootAICommand.Bench {
    /// The host the kind's model loads in, through the kits' loaders.
    func makeHost() throws -> ModelHost {
        let directory = URL(fileURLWithPath: model)
        switch kind {
        case "encoder":
            return ModelHost(loaders: ModelHostLoaders(spanEncoders: [
                CorpusKitHosting.spanEncoderModelID: CorpusKitHosting.spanEncoderLoader(directory: directory)]))
        case "pair":
            return ModelHost(loaders: ModelHostLoaders(pairScorers: [
                CorpusKitHosting.pairScorerModelID: CorpusKitHosting.pairScorerLoader(directory: directory)]))
        case "classifier":
            var loaders = ModelHostLoaders()
            MootAICommand.registerKitBackends(&loaders)
            return ModelHost(loaders: loaders)
        case "nuextract":
            return ModelHost(loaders: ModelHostLoaders())
        default:
            throw ValidationError("--kind is encoder, pair, classifier or nuextract")
        }
    }

    enum Parsed {
        case encoder([String])
        case pair([(query: String, passage: String)])
        case classifier(ModelPackageDescriptor?, [ClassificationRequest])
        case nuextract([String], CoreAINuExtractWorkerConfiguration)
    }

    func workload(host: ModelHost, parsed: Parsed, repeats: Int,
                  now: @escaping @Sendable () -> ContinuousClock.Instant, minimumSeconds: Double,
                  afterLoad: () async -> Void) async -> ModelBenchReport {
        switch parsed {
        case .encoder(let texts):
            return await ModelBench.encoder(host: host, model: CorpusKitHosting.spanEncoderModelID, texts: texts,
                                            repeats: repeats, now: now, minimumSeconds: minimumSeconds,
                                            afterLoad: afterLoad)
        case .pair(let pairs):
            return await ModelBench.pair(host: host, model: CorpusKitHosting.pairScorerModelID, pairs: pairs,
                                         repeats: repeats, now: now, minimumSeconds: minimumSeconds,
                                         afterLoad: afterLoad)
        case .classifier(nil, let requests):
            return await ModelBench.run(model: model, kind: "classifier", inputs: requests.count, repeats: repeats,
                                        host: host, now: now, minimumSeconds: minimumSeconds, afterLoad: afterLoad,
                                        first: { throw RuntimeFailure.unsupportedPackage }, item: { _ in })
        case .classifier(let descriptor?, let requests):
            return await ModelBench.classifier(host: host, descriptor: descriptor, judgeTemplateSHA256: nil,
                                               requests: requests, repeats: repeats, now: now,
                                               minimumSeconds: minimumSeconds, afterLoad: afterLoad)
        case .nuextract(let prompts, let engine):
            return await TinyExtractionBench.benchExtraction(
                host: host, extractor: engine, prompts: prompts, repeats: repeats,
                now: now, minimumSeconds: minimumSeconds, afterLoad: afterLoad)
        }
    }
}
#endif
