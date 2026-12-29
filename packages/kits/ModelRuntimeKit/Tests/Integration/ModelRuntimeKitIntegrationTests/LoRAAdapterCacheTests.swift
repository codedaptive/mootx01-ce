// codechi:test zit
import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("LoRA adapter cache")
struct LoRAAdapterCacheTests {
    private struct NoBackendFactory: ModelRuntimeBackendFactory {
        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
            throw RuntimeFailure.unavailableBackend
        }
    }

    private struct Fixture {
        let root: URL
        let package: URL
        let manager: ModelRuntimeManager
        let cache: LoRAAdapterCache
        let bytes: Int64

        init(headroom: Int64 = 0, overrides: [String: String] = [:]) throws {
            root = try LoRAFixtureWriter.temporaryDirectory()
            package = root.appendingPathComponent("contact")
            try LoRAFixtureWriter.writeAdapter(id: "contact", overrides: overrides, to: package)
            let manifest = try Data(contentsOf: package.appendingPathComponent("adapter-manifest.json"))
            let tensors = try Data(contentsOf: package.appendingPathComponent("adapter.safetensors"))
            try Data([1]).write(to: package.appendingPathComponent("extra"))
            try LoRAFixtureWriter.writeInstallRecord(files: ["adapter-manifest.json", "adapter.safetensors", "extra"], to: package)
            bytes = Int64(manifest.count + tensors.count + 1)
            manager = ModelRuntimeManager(limitBytes: bytes + headroom, hostPolicy: .inline, factory: NoBackendFactory())
            cache = LoRAAdapterCache(base: try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest()),
                                     manager: manager, locate: { [package] in $0 == "contact" ? package : nil })
        }

        func adapter(_ id: String = "contact", requestID: UUID = UUID()) async throws -> LoRAAdapter {
            try await cache.adapter(for: LoRAAdapterBoundRequest(
                requestID: requestID, adapterID: id, renderedInput: Data(), maximumOutputTokens: 1, deadline: Date()))
        }

        func charged() async -> Int64 { await manager.status(now: Date()).reservedBytes }
        func remove() { try? FileManager.default.removeItem(at: root) }
    }

    @Test("the first use loads and charges the installed bytes; a later use reads no disk")
    func holdsAfterFirstUse() async throws {
        let fixture = try Fixture()
        defer { fixture.remove() }
        let first = try await fixture.adapter()
        #expect(first.adapterID == "contact")
        #expect(await fixture.charged() == fixture.bytes)
        try FileManager.default.removeItem(at: fixture.package)
        #expect(try await fixture.cache.adapter(id: "contact") == first)
        #expect(await fixture.charged() == fixture.bytes)
    }

    @Test("concurrent first uses load and charge once")
    func concurrentFirstUsesShareOneLoad() async throws {
        let fixture = try Fixture()
        defer { fixture.remove() }
        async let first = fixture.adapter()
        async let second = fixture.adapter()
        let (one, two) = try await (first, second)
        #expect(one == two)
        #expect(await fixture.charged() == fixture.bytes)
    }

    @Test("an adapter over the budget is refused and not held")
    func refusesOverBudget() async throws {
        let fixture = try Fixture(headroom: -1)
        defer { fixture.remove() }
        await #expect(throws: LoRARefusal.resourceDenied(adapter: "contact")) { try await fixture.adapter() }
        #expect(await fixture.charged() == 0)
        try await fixture.manager.setMemoryBudget(bytes: fixture.bytes)
        _ = try await fixture.adapter()
        #expect(await fixture.charged() == fixture.bytes)
    }

    @Test("release drops the adapter and its charge, so a reservation that did not fit fits")
    func releaseFreesTheCharge() async throws {
        let fixture = try Fixture(headroom: 50)
        defer { fixture.remove() }
        let files = try PackageFiles()
        defer { files.remove() }
        let descriptor = try files.descriptor()
        try await fixture.manager.register(descriptor: descriptor)
        _ = try await fixture.adapter()
        let request = reserve("base", package: descriptor.packageID, bytes: 60)
        await #expect(throws: RuntimeFailure.resourceDenied) { try await fixture.manager.reserve(request: request) }
        await fixture.cache.release(adapterID: "unknown")
        #expect(await fixture.charged() == fixture.bytes)
        await fixture.cache.release(adapterID: "contact")
        #expect(await fixture.charged() == 0)
        _ = try await fixture.manager.reserve(request: request)
        await #expect(throws: LoRARefusal.resourceDenied(adapter: "contact")) { try await fixture.adapter() }
    }

    @Test("a request naming no adapter, or one not installed, is refused")
    func refusesUnknownAdapters() async throws {
        let fixture = try Fixture()
        defer { fixture.remove() }
        await #expect(throws: LoRARefusal.adapterNotInstalled(adapter: "")) { try await fixture.cache.adapter(id: "") }
        let requestID = UUID()
        await #expect(throws: LoRARefusal.noAdapter(requestID: requestID)) {
            try await fixture.adapter("", requestID: requestID)
        }
        await #expect(throws: LoRARefusal.adapterNotInstalled(adapter: "sales")) { try await fixture.adapter("sales") }
        #expect(await fixture.charged() == 0)
    }

    @Test("a package that fails its check, or holds another adapter, is refused and leaves no charge", arguments: [
        (["rank": "2"], LoRARefusal.rankMismatch(adapter: "contact", tensor: "layers.0.q_proj.a", rank: 2)),
        (["adapter_id": "\"sales\""], LoRARefusal.adapterNotInstalled(adapter: "contact")),
    ])
    func refusedLoadLeavesNoCharge(overrides: [String: String], refusal: LoRARefusal) async throws {
        let fixture = try Fixture(overrides: overrides)
        defer { fixture.remove() }
        await #expect(throws: refusal) { try await fixture.adapter() }
        #expect(await fixture.charged() == 0)
        await #expect(throws: refusal) { try await fixture.adapter() }
    }

    @Test("a loading adapter blocks no other adapter")
    func independentLoads() async throws {
        let root = try LoRAFixtureWriter.temporaryDirectory()
        defer { try? FileManager.default.removeItem(at: root) }
        for id in ["slow", "other"] {
            try LoRAFixtureWriter.writeAdapter(id: id, to: root.appendingPathComponent(id))
        }
        let manager = ModelRuntimeManager(limitBytes: 10000, hostPolicy: .inline, factory: NoBackendFactory())
        let (entered, signal) = AsyncStream<Void>.makeStream()
        let release = DispatchSemaphore(value: 0)
        let cache = LoRAAdapterCache(base: try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest()),
            manager: manager, locate: { root.appendingPathComponent($0) }, load: { (url: URL, base: LoRABaseManifest) throws(LoRARefusal) -> LoRAAdapter in
                if url.lastPathComponent == "slow" {
                    signal.finish()
                    #expect(release.wait(timeout: .now() + 10) == .success)
                }
                return try LoRAAdapter.load(directory: url, base: base)
            })
        async let slow = cache.adapter(id: "slow")
        for await _ in entered {}
        do {
            defer { release.signal() }
            #expect(try await cache.adapter(id: "other").adapterID == "other")
        }
        let completed = try await slow
        #expect(completed.adapterID == "slow")
    }
}
