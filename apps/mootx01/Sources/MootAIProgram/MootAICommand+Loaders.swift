#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit

extension MootAICommand {
    static func loaders(extractor: CoreAINuExtractWorkerConfiguration?, spanEncoder: URL?,
                        pairScorer: URL?) -> ModelHostLoaders {
        var loaders = ModelHostLoaders()
        registerKitBackends(&loaders)
        loaders.register(TinyExtractionOperation.operation(extractor: extractor))
        loaders.register(ModelBackendRegistration(
            name: "coreai-tiny", matches: { $0.architecture == CoreAITinyPackage.architecture },
            load: MootAIWire.backendLoader { descriptor, digest in
                try await CoreAITinyPackage.tinyBackend(descriptor: descriptor, judgeTemplateSHA256: digest)
            }))
        if let spanEncoder {
            loaders.spanEncoders[CorpusKitHosting.spanEncoderModelID] = CorpusKitHosting.spanEncoderLoader(directory: spanEncoder)
        }
        if let pairScorer {
            loaders.pairScorers[CorpusKitHosting.pairScorerModelID] = CorpusKitHosting.pairScorerLoader(directory: pairScorer)
        }
        return loaders
    }
}
#endif
