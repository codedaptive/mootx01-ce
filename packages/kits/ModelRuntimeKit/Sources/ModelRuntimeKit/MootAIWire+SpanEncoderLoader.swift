import Foundation

extension MootAIWire {
    public static func spanEncoderLoader(
        queue: ModelCompileAheadQueue = .shared, _ load: @escaping ModelHostLoaders.SpanEncoderLoader
    ) -> ModelHostLoaders.SpanEncoderLoader {
        { model, unit in
            try await compilingAhead(model: model, queue: queue,
                                     loaders: ModelHostLoaders(spanEncoders: [model: spanEncoderLoader(queue: queue, load)])) {
                try await load(model, unit)
            }
        }
    }
}
