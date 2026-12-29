#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit

extension CoreAIModelLoad {
    static func classingNotAModel<T>(_ body: () async throws -> T) async throws -> T {
        do {
            return try await body()
        } catch where isNotAModel(error) {
            logger.error("not a model: \(String(describing: error), privacy: .public)")
            throw RuntimeFailure.assetMismatch
        }
    }

    private static func isNotAModel(_ error: any Error) -> Bool {
        let ns = error as NSError
        return ns.domain == "CoreAIDelegates.AIModelCacheError" && ns.code == 3
            && !ModelProcessPolicy.isEngineRefusal(error) && !isCoreAIGPUFallback(error)
    }
}
#endif
