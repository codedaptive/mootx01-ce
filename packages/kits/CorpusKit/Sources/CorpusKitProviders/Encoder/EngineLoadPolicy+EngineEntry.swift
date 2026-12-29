#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders

extension EngineLoadPolicy {
    func skipMissingEngineEntry(_ asset: URL) throws {
        let entry = CoreAICompiledCache.entry(asset: asset, root: cacheRoot) {
            try CoreAIModelLoad.unitEntryReader($0, .neuralEngine)
        }
        guard entry != .missing else {
            throw ModelComputeLadder.NoRung(
                reason: "\(ModelComputeUnit.neuralEngine.rawValue): \(ModelCompileAhead.notCompiledAtUseReason)")
        }
    }
}
#else
import Foundation

extension EngineLoadPolicy {
    func skipMissingEngineEntry(_ asset: URL) throws {}
}
#endif
