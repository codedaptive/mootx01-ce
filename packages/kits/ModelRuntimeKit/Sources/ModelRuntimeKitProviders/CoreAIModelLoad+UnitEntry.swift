#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

extension CoreAIModelLoad {
    @TaskLocal public static var unitEntryReader: @Sendable (URL, ModelComputeUnit) throws -> Bool = { asset, unit in
        try AIModelCache.default.model(for: asset, options: options(unit)) != nil
    }

    static func unitEntry(_ unit: ModelComputeUnit, asset: URL, cacheRoot: URL) -> ModelCompiledEntry {
        guard unit != .cpu else { return .none }
        return CoreAICompiledCache.entry(asset: asset, root: cacheRoot) { try unitEntryReader($0, unit) }
    }

    static func unitEntry(_ unit: ModelComputeUnit, assets: [URL], cacheRoot: URL) -> ModelCompiledEntry {
        let entries = assets.map { unitEntry(unit, asset: $0, cacheRoot: cacheRoot) }
        if entries.contains(.unreadable) { return .unreadable }
        if entries.allSatisfy({ $0 == .none }) { return .none }
        return entries.allSatisfy { $0 == .inPlace } ? .inPlace : .missing
    }
}
#endif
