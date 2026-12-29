import Foundation

extension MootAIWire {
    public static func pairScorerLoader(
        queue: ModelCompileAheadQueue = .shared, _ load: @escaping ModelHostLoaders.PairScorerLoader
    ) -> ModelHostLoaders.PairScorerLoader {
        { model, unit in
            try await compilingAhead(model: model, queue: queue,
                                     loaders: ModelHostLoaders(pairScorers: [model: pairScorerLoader(queue: queue, load)])) {
                try await load(model, unit)
            }
        }
    }
}
