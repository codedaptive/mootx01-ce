#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

extension CoreAIModelLoadTests {
    struct CompileAheadRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let engineError: String
        var markers: [String]? = nil
        let outcomes: [ModelUnitCompile.Outcome]
        let notes: Int
    }

    @Test("compile ahead through Core AI bars the GPU only on a refusal that stops a waiting load", arguments: [
        CompileAheadRow(testDescription: "Core AI's GPU fallback under wait bars nothing",
                        engineError: "the Neural Engine refused the compile of model.aimodel (transient; retry later): "
                            + "Full compile with ANE as preferred device failed. Falling back to full compile on GPU.",
                        outcomes: [.failed("the Neural Engine refused the compile of model.aimodel (transient; retry "
                            + "later): Full compile with ANE as preferred device failed. Falling back to full "
                            + "compile on GPU."), .compiled, .nothingToCompile],
                        notes: 0),
        CompileAheadRow(testDescription: "Core AI's marked GPU fallback under wait bars nothing",
                        engineError: "", markers: ["E5RT: ANE load failed! (11)",
                            "Full compile with ANE as preferred device failed. Falling back to full compile on GPU."],
                        outcomes: [.failed("the Neural Engine refused the compile of model.aimodel (transient; retry "
                            + "later)"), .compiled, .nothingToCompile],
                        notes: 0),
        CompileAheadRow(testDescription: "another engine refusal under wait bars the GPU",
                        engineError: "Program load failed — no ANE resources (transient; retry)",
                        outcomes: [.failed("member: the Neural Engine refused it: Program load failed — no ANE "
                            + "resources (transient; retry)"), .barredByEngineRefusal, .nothingToCompile],
                        notes: 1),
    ])
    func compileAheadThroughCoreAI(_ row: CompileAheadRow) async throws {
        let (root, asset, cache) = try compileAheadAsset()
        defer { try? FileManager.default.removeItem(at: root) }
        let notes = Mutex(0)
        let loaders = ModelHostLoaders(backends: { _, _ in
            try await CoreAIModelLoad.load(asset, name: "member", preferring: .neuralEngine,
                                           recordingIn: ModelPlacements(), rule: .wait, gpuFirst: [], startUnit: nil,
                                           refusedInProcess: { false }, noteRefusal: { notes.withLock { $0 += 1 } },
                                           cacheRoot: cache) { options in
                if options == SpecializationOptions(preferredComputeUnitKind: .neuralEngine) {
                    if let markers = row.markers { throw MarkedRefusal(markers: markers) }
                    throw CompileAheadEngineError(description: row.engineError)
                }
                return ()
            }
            return (CompileAheadBackend(), nil)
        })
        let descriptor = try validDescriptor()
        let compiles = await withEngineGuard(nil) {
            await CoreAIModelLoad.$unitEntryReader.withValue({ _, _ in false }) {
                await ModelCompileAhead.compile(descriptor, loaders: loaders,
                                                units: [.neuralEngine, .gpu, .cpu]) { _, _ in }
            }
        }
        #expect(compiles.map(\.outcome) == row.outcomes)
        #expect(notes.withLock { $0 } == row.notes)
    }

    private func compileAheadAsset() throws -> (root: URL, asset: URL, cache: URL) {
        let fm = FileManager.default, root = fm.temporaryDirectory.appendingPathComponent("ahead-\(UUID().uuidString)")
        let asset = root.appendingPathComponent("model.aimodel"), cache = root.appendingPathComponent("cache")
        try fm.createDirectory(at: asset, withIntermediateDirectories: true)
        try fm.createDirectory(at: cache, withIntermediateDirectories: true)
        try Data((0..<32).map { UInt8($0) }).write(to: asset.appendingPathComponent("main.hash"))
        return (root, asset, cache)
    }
}

private struct CompileAheadEngineError: Error, CustomStringConvertible {
    let description: String
}

private struct CompileAheadBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.inferenceFailed }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.inferenceFailed }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}
#endif
