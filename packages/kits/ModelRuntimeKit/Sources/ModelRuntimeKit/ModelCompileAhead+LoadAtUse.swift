import Foundation

extension ModelCompileAhead {
    public static func loadAtUse<T>(
        model: String,
        queue: ModelCompileAheadQueue = .shared,
        _ load: () async throws -> T,
        compile: @escaping @Sendable (String, ModelComputeUnit) async -> [ModelUnitCompile]
    ) async throws -> T {
        let (loaded, missing) = await capturingMissing { () async -> Result<T, any Error> in
            do {
                return .success(try await load())
            } catch {
                return .failure(error)
            }
        }
        for unit in missing {
            await queue.enqueue(model: model, unit: unit) { await compile(model, unit) }
        }
        return try loaded.get()
    }
}
