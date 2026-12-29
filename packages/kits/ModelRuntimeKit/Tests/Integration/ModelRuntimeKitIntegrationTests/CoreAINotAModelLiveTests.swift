#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import Testing
import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

@Suite("CoreAINotAModelLive", .serialized, .processQuiet(.exclusive))
struct CoreAINotAModelLiveTests {
    @Test(arguments: [true, false], ModelComputeUnit.allCases)
    func coreAIOpenSignature(junkFile: Bool, unit: ModelComputeUnit) async throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("ladder-\(UUID().uuidString)", isDirectory: true)
        defer { try? fm.removeItem(at: root) }
        let asset = root.appendingPathComponent("model.aimodel", isDirectory: true)
        try fm.createDirectory(at: asset, withIntermediateDirectories: true)
        if junkFile {
            try Data("not a model".utf8).write(to: asset.appendingPathComponent("junk.bin"))
        }

        do {
            _ = try await AIModel(contentsOf: asset, options: CoreAIModelLoad.options(unit))
            Issue.record("Expected Core AI to reject the asset")
        } catch {
            let ns = error as NSError
            #expect(ns.domain == "CoreAIDelegates.AIModelCacheError")
            #expect(ns.code == 3)
            #expect(!ModelProcessPolicy.isEngineRefusal(error))
            #expect(!CoreAICompiledCache.isPurgedSpecialization(error))
        }
    }

    @Test(arguments: [true, false], [ModelComputeUnit.neuralEngine, .cpu])
    func notAModelEndsAssetMismatch(junkFile: Bool, unit: ModelComputeUnit) async throws {
        let saved = CoreAIModelLoad.engineGuard
        CoreAIModelLoad.engineGuard = nil
        defer { CoreAIModelLoad.engineGuard = saved }
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("ladder-\(UUID().uuidString)", isDirectory: true)
        defer { try? fm.removeItem(at: root) }
        let asset = root.appendingPathComponent("model.aimodel", isDirectory: true)
        try fm.createDirectory(at: asset, withIntermediateDirectories: true)
        if junkFile {
            try Data("not a model".utf8).write(to: asset.appendingPathComponent("junk.bin"))
        }

        do {
            _ = try await CoreAIModelLoad.model(contentsOf: asset, preferring: unit, name: "not-a-model",
                                                recordingIn: ModelPlacements())
            Issue.record("Expected an asset mismatch")
        } catch {
            #expect((error as? RuntimeFailure) == .assetMismatch)
        }
    }
}
#endif
