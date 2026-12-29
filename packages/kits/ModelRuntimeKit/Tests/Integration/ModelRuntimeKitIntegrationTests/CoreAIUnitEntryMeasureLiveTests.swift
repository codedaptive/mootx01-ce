#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Testing
@testable import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

@Suite("Core AI unit entry measurement", .serialized, .processQuiet(.shared),
       .enabled(if: ProcessInfo.processInfo.environment["MOOT_COL_SMALL_COREAI_ASSET"] != nil))
struct CoreAIUnitEntryMeasureLiveTests: MootAIChildFixtures {
    @Test func measureUnitEntries() async throws {
        let asset = URL(fileURLWithPath: try #require(ProcessInfo.processInfo.environment["MOOT_COL_SMALL_COREAI_ASSET"]),
                        isDirectory: true)
        let name = try CoreAICompiledCache.entryName(hashFile: asset.appendingPathComponent("main.hash"))
        let hex = try #require(name)
        let dir = CoreAICompiledCache.defaultRoot.appendingPathComponent(CoreAICompiledCache.currentOSVersion)
            .appendingPathComponent(CoreAICompiledCache.cacheFolderName()).appendingPathComponent(hex)
        let fm = FileManager.default
        func keys() -> [String] { ((try? fm.contentsOfDirectory(atPath: dir.path)) ?? []).sorted() }
        try? AIModelCache.default.deleteEntries(for: asset)
        defer { try? AIModelCache.default.deleteEntries(for: asset) }
        let root = try scratch()
        defer { try? fm.removeItem(at: root) }
        let descriptor = try proxyDescriptor(in: root)
        let loaders = ModelHostLoaders(backends: MootAIWire.backendLoader(queue: ModelCompileAheadQueue()) { _, _ in
            try await CoreAIModelLoad.model(contentsOf: asset, preferring: .neuralEngine,
                                            name: "unit-entry-measure", recordingIn: ModelPlacements()) { _ in
                UnitEntryMeasureBackend()
            }
        })
        let engine = await ModelCompileAhead.compile(descriptor, loaders: loaders, units: [.neuralEngine], announce: { _, _ in })
        let engineKeys = Set(keys())
        #expect(engine == [ModelUnitCompile(model: descriptor.packageID, unit: .neuralEngine, outcome: .compiled)])
        #expect(!engineKeys.isEmpty)
        #expect(CoreAIModelLoad.unitEntry(.neuralEngine, asset: asset, cacheRoot: CoreAICompiledCache.defaultRoot) == .inPlace)
        let gpu = await ModelCompileAhead.compile(descriptor, loaders: loaders, units: [.gpu], announce: { _, _ in })
        #expect(gpu == [ModelUnitCompile(model: descriptor.packageID, unit: .gpu, outcome: .compiled)])
        _ = try await CoreAIModelLoad.model(contentsOf: asset, preferring: .gpu, name: "unit-entry-measure-gpu",
                                            recordingIn: ModelPlacements()) { _ in true }
        #expect(CoreAIModelLoad.unitEntry(.gpu, asset: asset, cacheRoot: CoreAICompiledCache.defaultRoot) == .inPlace)
        let gpuKeys = Set(keys()).subtracting(engineKeys)
        for key in engineKeys {
            try fm.removeItem(at: dir.appendingPathComponent(key))
        }
        #expect(CoreAIModelLoad.unitEntry(.neuralEngine, asset: asset, cacheRoot: CoreAICompiledCache.defaultRoot) == .missing)
        #expect(CoreAIModelLoad.unitEntry(.gpu, asset: asset, cacheRoot: CoreAICompiledCache.defaultRoot)
            == (gpuKeys.isEmpty ? .missing : .inPlace))
        let again = await ModelCompileAhead.compile(descriptor, loaders: loaders, units: [.neuralEngine], announce: { _, _ in })
        #expect(again == [ModelUnitCompile(model: descriptor.packageID, unit: .neuralEngine, outcome: .compiled)])
        #expect(CoreAIModelLoad.unitEntry(.gpu, asset: asset, cacheRoot: CoreAICompiledCache.defaultRoot) == .inPlace)
        #expect(engineKeys.isSubset(of: Set(keys())))
        #expect(CoreAIModelLoad.unitEntry(.neuralEngine, asset: asset, cacheRoot: CoreAICompiledCache.defaultRoot) == .inPlace)
        if !gpuKeys.isEmpty {
            #expect(gpuKeys.isSubset(of: Set(keys())))
        }
    }
}

private struct UnitEntryMeasureBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.inferenceFailed }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.inferenceFailed }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}
#endif
