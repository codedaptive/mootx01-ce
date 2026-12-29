#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
import Testing
@testable import ModelRuntimeKitProviders

@Suite("CoreAILoadDescriptors", .serialized, .processQuiet(.exclusive))
struct CoreAILoadDescriptorTests {
    @Test func failedLoadsReleaseTheirDescriptors() async throws {
        let saved = CoreAIModelLoad.engineGuard
        CoreAIModelLoad.engineGuard = nil
        defer { CoreAIModelLoad.engineGuard = saved }
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("fd-probe-\(UUID().uuidString)", isDirectory: true)
        defer { try? fm.removeItem(at: root) }
        let asset = root.appendingPathComponent("model.aimodel", isDirectory: true)
        try fm.createDirectory(at: asset, withIntermediateDirectories: true)
        try Data("not a model".utf8).write(to: asset.appendingPathComponent("junk.bin"))
        let units: [ModelComputeUnit] = [.cpu, .neuralEngine, .gpu]
        try await DescriptorProbe.measure("failedLoadsReleaseTheirDescriptors") { index in
            do {
                _ = try await CoreAIModelLoad.model(contentsOf: asset, preferring: units[(index + units.count) % units.count],
                                                    name: "fd-probe-failed", recordingIn: ModelPlacements())
                Issue.record("Expected an asset mismatch")
            } catch {
                #expect((error as? RuntimeFailure) == .assetMismatch)
            }
        }
    }

    @Test(.enabled(if: ProcessInfo.processInfo.environment["MOOT_COL_SMALL_COREAI_ASSET"] != nil))
    func builtThenDroppedLoadsReleaseTheirDescriptors() async throws {
        let asset = URL(fileURLWithPath: try #require(ProcessInfo.processInfo.environment["MOOT_COL_SMALL_COREAI_ASSET"]),
                        isDirectory: true)
        try await DescriptorProbe.measure("builtThenDroppedLoadsReleaseTheirDescriptors") { _ in
            do {
                let _: Void = try await CoreAIModelLoad.model(contentsOf: asset, preferring: .cpu,
                    name: "fd-probe-dropped", recordingIn: ModelPlacements()) { model in
                        _ = try model.loadFunction(named: "fd-probe-absent")
                        throw RuntimeFailure.inferenceFailed
                    }
                Issue.record("Expected inference failure")
            } catch {
                #expect((error as? RuntimeFailure) == .inferenceFailed)
            }
        }
    }

    @Test(.enabled(if: ProcessInfo.processInfo.environment["MOOT_COL_SMALL_COREAI_ASSET"] != nil))
    func refusedLoadsReleaseTheirDescriptors() async throws {
        let asset = URL(fileURLWithPath: try #require(ProcessInfo.processInfo.environment["MOOT_COL_SMALL_COREAI_ASSET"]),
                        isDirectory: true)
        let fm = FileManager.default
        let cacheRoot = fm.temporaryDirectory.appendingPathComponent("fd-probe-cache-\(UUID().uuidString)", isDirectory: true)
        try fm.createDirectory(at: cacheRoot, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: cacheRoot) }
        try await DescriptorProbe.measure("refusedLoadsReleaseTheirDescriptors") { _ in
            do {
                let _: Void = try await CoreAIModelLoad.load(asset, name: "fd-probe-refused", preferring: .cpu,
                    recordingIn: ModelPlacements(), rule: .fallBack, gpuFirst: [], startUnit: nil,
                    refusedInProcess: { false }, noteRefusal: {}, cacheRoot: cacheRoot) { options in
                        let model = try await AIModel(contentsOf: asset, options: options)
                        _ = try model.loadFunction(named: "fd-probe-absent")
                        throw ModelEngineRefusal(model: "fd-probe-refused", reason: "probe refusal")
                    }
                Issue.record("Expected a model engine refusal")
            } catch {
                #expect(error is ModelEngineRefusal)
            }
        }
    }
}
#endif
