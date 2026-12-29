import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import ModelRuntimeKit
import ModelRuntimeKitTestSupport

@Suite struct LoRATemplateAdapterLoaderIntegrationTests {
    private struct NoBackendFactory: ModelRuntimeBackendFactory {
        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
            throw RuntimeFailure.unavailableBackend
        }
    }

    @Test(arguments: [false, true])
    func load(checksumMismatch: Bool) async throws {
        let root = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        let baseDirectory = root.appendingPathComponent("base")
        let adapterDirectory = root.appendingPathComponent("adapter")
        try LoRAFixtureWriter.writeBase(to: baseDirectory)
        let overrides = checksumMismatch ? ["base_checkpoint_sha256": "\"cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd\""] : [:]
        try LoRAFixtureWriter.writeAdapter(id: "a", overrides: overrides, to: adapterDirectory)
        try LoRAFixtureWriter.writeInstallRecord(files: ["adapter-manifest.json", "adapter.safetensors"], to: adapterDirectory)
        let cache = LoRAAdapterCache(base: try LoRABaseManifest.read(directory: baseDirectory),
            manager: ModelRuntimeManager(limitBytes: .max, hostPolicy: .inline, factory: NoBackendFactory()),
            locate: { $0 == "a" ? adapterDirectory : nil })
        let result = await LoRATemplateAdapterLoader(cache: cache).load(adapterID: "a")
        let expected: TemplateAdapterLoad = checksumMismatch
            ? .refused(reason: "adapter a was trained on base cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd; the resident base is abababababababababababababababababababababababababababababababab")
            : .loaded
        #expect(result == expected)
    }

    @Test func loadMissingAdapter() async throws {
        let base = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        let manager = ModelRuntimeManager(limitBytes: .max, hostPolicy: .inline, factory: NoBackendFactory())
        let cache = LoRAAdapterCache(base: base, manager: manager, locate: { _ in nil })
        let loader = LoRATemplateAdapterLoader(cache: cache)
        #expect(await loader.load(adapterID: "missing") == .notInstalled)
    }
}
