#if os(macOS) && canImport(CoreAI)
import ModelRuntimeKit

struct TinyCompileAhead: Sendable {
    let configuration: CoreAINuExtractWorkerConfiguration
    var queue: ModelCompileAheadQueue = .shared
    var claim: CoreAITinyLoadClaim = .process
    var load: CoreAINuExtractInlineFactExtractor.Load = CoreAINuExtractInlineFactExtractor.nativeLoad

    func capturing<T>(_ work: () async throws -> T) async throws -> T {
        try await ModelCompileAhead.loadAtUse(model: TinyExtractionOperation.model, queue: queue, work) { _, unit in await compile([unit]) }
    }

    func compile(_ units: [ModelComputeUnit]) async -> [ModelUnitCompile] {
        await ModelCompileAhead.compile(model: TinyExtractionOperation.model, units: units,
                                        announce: { _, _ in }) { _ in try await loadAndUnload() }
    }

    private func loadAndUnload() async throws {
        try await loadOnce()
        claim.release()
    }

    private func loadOnce() async throws {
        let extractor = CoreAINuExtractInlineFactExtractor(configuration: configuration, aroundLoad: nil,
                                                           placements: ModelPlacements(), claim: claim, load: load)
        _ = try await extractor.runtime()
    }
}
#endif
