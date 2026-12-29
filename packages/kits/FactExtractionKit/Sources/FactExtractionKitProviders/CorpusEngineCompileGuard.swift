#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import Foundation
import ModelRuntimeKitProviders

/// CorpusKit's `CoreAIEngineGuard` as the guard ModelRuntimeKit's
/// `CoreAIModelLoad` runs every Neural Engine rung under: the product sets it
/// once (`CoreAIModelLoad.engineGuard`) before its first fact-chain load
/// (FACTEXTRACTIONKIT_SPEC § The compute ladder).
public struct CorpusEngineCompileGuard: CoreAIEngineCompileGuard {
    public init() {}

    public func compile<T>(_ asset: URL, _ load: () async throws -> T) async throws -> T {
        try await CoreAIEngineGuard.compile(asset, load)
    }
}
#endif
