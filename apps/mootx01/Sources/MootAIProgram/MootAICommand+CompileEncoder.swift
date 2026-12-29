#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit
import MootFactExtractorActivation

extension MootAICommand.Compile {
    static func encoderLoaders(_ encoder: RequiredEncoder, directory: URL) -> ModelHostLoaders {
        MootAICommand.loaders(extractor: nil, spanEncoder: encoder == .spanEncoder ? directory : nil,
                              pairScorer: encoder == .pairScorer ? directory : nil)
    }

    static func compileEncoder(_ encoder: RequiredEncoder, directory: URL, units: [ModelComputeUnit]) async {
        let outcomes = await ModelCompileAhead.compile(model: directory.lastPathComponent,
                                                       loaders: encoderLoaders(encoder, directory: directory),
                                                       units: units,
                                                       announce: { model, unit in
                                                           emit(MootAICompileLine.announce(model: model, unit: unit))
                                                       })
        units.compactMap { unit in outcomes.first { $0.unit == unit } }
            .map(MootAICompileLine.line).forEach(emit)
    }
}
#endif
