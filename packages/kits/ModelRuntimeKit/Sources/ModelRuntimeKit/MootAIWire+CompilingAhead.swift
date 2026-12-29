import Foundation

extension MootAIWire {
    static func compilingAhead<T>(
        model: String, queue: ModelCompileAheadQueue, loaders: ModelHostLoaders, _ load: () async throws -> T
    ) async throws -> T {
        try await ModelCompileAhead.loadAtUse(model: model, queue: queue, load) { model, unit in
            await ModelCompileAhead.compile(model: model, loaders: loaders, units: [unit], announce: { _, _ in })
        }
    }
}
