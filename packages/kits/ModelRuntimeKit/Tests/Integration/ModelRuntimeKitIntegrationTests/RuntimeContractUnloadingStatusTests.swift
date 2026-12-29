import Foundation
import Testing
@testable import ModelRuntimeKit
import ModelRuntimeKitTestSupport

@Suite("Runtime status while unloading")
struct RuntimeContractUnloadingStatusTests {
    private func whileUnloading<Value: Sendable>(
        _ unload: @escaping @Sendable (ModelRuntimeManager, _ loaded: String, _ other: String) async throws -> Value
    ) async throws -> (manager: ModelRuntimeManager, during: RuntimeStatus, value: Value) {
        let files = try PackageFiles()
        defer { files.remove() }
        let (a, b) = (try files.descriptor(revision: "fixture-a"), try files.descriptor(revision: "fixture-b"))
        let gate = RefusalGate()
        let backend = SampledBackend(residentBytes: 5, workerBytes: 7, unloadGate: gate)
        let manager = ModelRuntimeManager(limitBytes: 150, hostPolicy: .worker,
            factory: PerPackageFactory(backends: [a.packageID: backend]), idleSeconds: 600)
        for descriptor in [a, b] { try await manager.register(descriptor: descriptor) }
        let lease = try await manager.reserve(request: reserve("estate", package: a.packageID, bytes: 0))
        _ = try await manager.session(packageID: a.packageID, reservation: lease)
        await manager.release(reservation: lease)

        let unloading = Task { try await unload(manager, a.packageID, b.packageID) }
        let entered = await waitForRefusalState { await gate.didEnter() }
        let during = await manager.status(now: Date())
        await gate.open()
        let value = try await unloading.value
        let after = await manager.status(now: Date())

        try #require(entered, "the call must reach the backend's unload")
        #expect(during.loadedPackages == [a.packageID], "a package stays loaded until its unload returns")
        #expect(during.physicalCopies == 1, "a copy stays counted until its unload returns")
        #expect(during.reservedBytes == 100, "an unloading backend stays charged until its unload returns")
        #expect(during.unobservedBackends == 1, "an unloading backend is skipped like a busy one")
        #expect(during.observedResidentBytes == nil)
        #expect(during.observedWorkerBytes == nil)
        #expect(await backend.samplerCalls() == 0, "status never samples an unloading backend")
        #expect(after.loadedPackages.isEmpty)
        #expect(after.physicalCopies == 0)
        return (manager, during, value)
    }

    @Test("status counts a package loaded while its idle unload runs")
    func statusCountsAPackageLoadedWhileItsIdleUnloadRuns() async throws {
        _ = try await whileUnloading { manager, _, _ in
            await manager.releaseIdle(now: Date().addingTimeInterval(3600))
        }
    }

    @Test("status counts a package loaded while its admission eviction runs")
    func statusCountsAPackageLoadedWhileItsAdmissionEvictionRuns() async throws {
        let (manager, _, lease) = try await whileUnloading { manager, _, other in
            try await manager.reserve(request: reserve("estate", package: other, bytes: 0))
        }
        await manager.release(reservation: lease)
    }

    @Test("status counts a package loaded while unloadIfIdle runs")
    func statusCountsAPackageLoadedWhileUnloadIfIdleRuns() async throws {
        let unloaded = try await whileUnloading { manager, loaded, _ in
            await manager.unloadIfIdle(packageID: loaded)
        }.value
        #expect(unloaded)
    }
}
