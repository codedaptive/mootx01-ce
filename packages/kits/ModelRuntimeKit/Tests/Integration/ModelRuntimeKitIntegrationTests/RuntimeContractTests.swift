import Foundation
import Synchronization
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("ModelRuntimeKit lifecycle contracts")
struct RuntimeContractTests {
    @Test("one compatible classifier is shared across owners with bounded aggregate admission and idle release")
    func sharedPackageAndRequestIsolation() async throws {
        let files = try PackageFiles()
        defer { files.remove() }
        let descriptor = try files.descriptor()
        let backend = ScriptedBackend(residentBytes: 80, workerBytes: 120)
        let factory = ScriptedFactory(backend: backend)
        let manager = ModelRuntimeManager(limitBytes: 250, hostPolicy: .worker, factory: factory, idleSeconds: 0.05)
        try await manager.register(descriptor: descriptor)
        try await manager.registerExternalAllocation(ExternalRuntimeAllocation(
            id: "arctic", ownerID: "shared-runtime", estimatedPeakBytes: 60))

        let first = try await manager.reserve(request: reserve("estate-a", package: descriptor.packageID, bytes: 10))
        let second = try await manager.reserve(request: reserve("estate-b", package: descriptor.packageID, bytes: 10))
        do {
            _ = try await manager.reserve(request: reserve("estate-c", package: descriptor.packageID, bytes: 71))
            Issue.record("aggregate process admission must reject an over-budget owner")
        } catch let failure as RuntimeFailure {
            #expect(failure == .resourceDenied)
        }

        let sessionA = try await manager.session(packageID: descriptor.packageID, reservation: first)
        let sessionB = try await manager.session(packageID: descriptor.packageID, reservation: second)
        #expect(sessionA.packageID == sessionB.packageID)
        let loads: Int = await factory.loadCount()
        #expect(loads == 1)

        let requestA = classification("alpha", labels: [("person", "Person"), ("place", "Place")])
        let requestB = classification("beta", labels: [("urgent", "Urgent"), ("routine", "Routine")])
        let resultA: RuntimeClassification = try await manager.classify(request: requestA, session: sessionA)
        let resultB: RuntimeClassification = try await manager.classify(request: requestB, session: sessionB)
        #expect(resultA.requestID == requestA.requestID)
        let labelsA: [String] = resultA.scores.map(\.labelID)
        #expect(labelsA == ["person", "place"])
        #expect(resultB.requestID == requestB.requestID)
        let labelsB: [String] = resultB.scores.map(\.labelID)
        #expect(labelsB == ["urgent", "routine"])
        let recordedA: [String] = await backend.recordedLabels(for: requestA.requestID)
        #expect(recordedA == ["person", "place"])
        let recordedB: [String] = await backend.recordedLabels(for: requestB.requestID)
        #expect(recordedB == ["urgent", "routine"])

        let status: RuntimeStatus = await manager.status(now: Date())
        #expect(status.physicalCopies == 1 && status.loadedPackages == [descriptor.packageID])
        #expect(status.reservedBytes == 180)
        #expect(status.observedResidentBytes == 80 && status.observedWorkerBytes == 120)
        #expect(status.unobservedBackends == 0, "an idle backend that answers both fields is observed")
        #expect(status.externalEstimatedBytes == 60)
        #expect(status.externalObservedResidentBytes == nil && status.externalObservedWorkerBytes == nil,
            "estimated bytes must stay distinct from an absent native measurement")

        let sampleTime = Date(timeIntervalSince1970: 1_700_000_100)
        try await manager.updateExternalAllocation(ExternalRuntimeAllocation(
            id: "arctic", ownerID: "shared-runtime", estimatedPeakBytes: 60,
            observedResidentBytes: 80, observedWorkerBytes: 40, sampledAt: sampleTime, workerIncluded: true))
        let sampled: RuntimeStatus = await manager.status(now: sampleTime)
        #expect(sampled.reservedBytes == 200, "included child-worker bytes must not be double-counted for admission")
        #expect(sampled.externalObservedResidentBytes == 80 && sampled.externalObservedWorkerBytes == 40)
        #expect(sampled.externalSamplesAt == sampleTime)
        try await manager.updateExternalAllocation(ExternalRuntimeAllocation(
            id: "arctic", ownerID: "shared-runtime", estimatedPeakBytes: 60,
            observedResidentBytes: 80, observedWorkerBytes: 40, sampledAt: sampleTime, workerIncluded: false))
        let separatelyMeasuredBytes: Int64 = await manager.status(now: sampleTime).reservedBytes
        #expect(separatelyMeasuredBytes == 240,
            "a separately measured worker must count toward the process allowance")
        do {
            try await manager.updateExternalAllocation(ExternalRuntimeAllocation(
                id: "arctic", ownerID: "shared-runtime", estimatedPeakBytes: 200,
                observedResidentBytes: 80, observedWorkerBytes: 40, sampledAt: sampleTime, workerIncluded: false))
            Issue.record("an external allocation update above the process limit must be rejected")
        } catch let failure as RuntimeFailure {
            #expect(failure == .resourceDenied)
        }
        let afterRejectedUpdate: RuntimeStatus = await manager.status(now: sampleTime)
        #expect(afterRejectedUpdate.reservedBytes == 240 && afterRejectedUpdate.externalEstimatedBytes == 60)
        #expect(afterRejectedUpdate.externalObservedResidentBytes == 80 && afterRejectedUpdate.externalObservedWorkerBytes == 40,
            "rejected accounting updates must retain the previous sample")

        await manager.release(reservation: first)
        await manager.release(reservation: first)
        try await Task.sleep(nanoseconds: 120_000_000)
        let heldCopies: Int = (await manager.status(now: Date())).physicalCopies
        #expect(heldCopies == 1,
            "a remaining reservation keeps the shared package resident beyond its idle interval")
        let unloadsWhileHeld: Int = await backend.unloadCount()
        #expect(unloadsWhileHeld == 0)
        await manager.release(reservation: second)
        await manager.releaseExternalAllocation(id: "arctic")
        #expect(await waitForPhysicalCopies(manager, count: 0), "idle package should unload without releaseIdle")
        let unloadsAfterIdle: Int = await backend.unloadCount()
        #expect(unloadsAfterIdle == 1)

        let reloadedLease = try await manager.reserve(request: reserve("estate-reload", package: descriptor.packageID, bytes: 1))
        _ = try await manager.session(packageID: descriptor.packageID, reservation: reloadedLease)
        try await Task.sleep(nanoseconds: 120_000_000)
        let reloadedCopies: Int = (await manager.status(now: Date())).physicalCopies
        #expect(reloadedCopies == 1,
            "a renewed active lease keeps the reloaded package resident")
        let unloadsWhileReloaded: Int = await backend.unloadCount()
        #expect(unloadsWhileReloaded == 1)
        await manager.release(reservation: reloadedLease)
        #expect(await waitForPhysicalCopies(manager, count: 0), "released reloaded package should become idle-unload eligible")
        let unloadsAfterReload: Int = await backend.unloadCount()
        #expect(unloadsAfterReload == 2)
        let finalCapabilities: [RuntimeCapability] = await manager.capabilities()
        #expect(finalCapabilities.contains { (capability: RuntimeCapability) -> Bool in
            capability.packageID == descriptor.packageID && capability.configured && capability.lazyReady })
    }
}

private func classification(_ text: String,
                            labels: [(String, String)] = [("label", "Label")],
                            deadline: Date = Date(timeIntervalSinceNow: 60)) -> ClassificationRequest {
    ClassificationRequest(requestID: UUID(), text: text,
        labels: labels.map { RuntimeLabel(id: $0.0, text: $0.1) }, multiLabel: true,
        taskRecipe: "p08-scripted", limit: labels.count, deadline: deadline)
}

private func waitForPhysicalCopies(_ manager: ModelRuntimeManager, count: Int) async -> Bool {
    let deadline = Date(timeIntervalSinceNow: 3)
    while Date() < deadline {
        if await manager.status(now: Date()).physicalCopies == count { return true }
        try? await Task.sleep(nanoseconds: 20_000_000)
    }
    return await manager.status(now: Date()).physicalCopies == count
}

private actor ScriptedFactory: ModelRuntimeBackendFactory {
    private let backend: ScriptedBackend
    private var loads = 0
    init(backend: ScriptedBackend = ScriptedBackend()) { self.backend = backend }
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        loads += 1
        return backend
    }
    func loadCount() -> Int { loads }
}

private actor ScriptedBackend: ModelRuntimeBackend {
    private let residentBytes: Int64
    private let workerBytes: Int64
    private var blockedIDs: Set<String>
    private var entered = Set<UUID>()
    private var calls: [String] = []
    private var textByRequest: [UUID: String] = [:]
    private var labelsByRequest: [UUID: [String]] = [:]
    private var continuations: [UUID: CheckedContinuation<RuntimeClassification, Error>] = [:]
    private var entryWaiters: [UUID: CheckedContinuation<Void, Never>] = [:]
    private var cancelled: [String] = []
    private var unloads = 0

    init(residentBytes: Int64 = 0, workerBytes: Int64 = 0, blockedIDs: Set<String> = []) {
        self.residentBytes = residentBytes; self.workerBytes = workerBytes; self.blockedIDs = blockedIDs
    }

    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        calls.append(request.text)
        textByRequest[request.requestID] = request.text
        labelsByRequest[request.requestID] = request.labels.map(\.id)
        entered.insert(request.requestID)
        entryWaiters.removeValue(forKey: request.requestID)?.resume()
        if blockedIDs.contains(request.text) {
            return try await withCheckedThrowingContinuation { continuations[request.requestID] = $0 }
        }
        return output(for: request)
    }

    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        RuntimeGeneration(bytes: request.renderedInput, stopReason: "fixture", inputTokens: 1, outputTokens: 1)
    }
    func cancel(requestID: UUID) async {
        cancelled.append(textByRequest[requestID] ?? requestID.uuidString)
        if let continuation = continuations.removeValue(forKey: requestID) {
            continuation.resume(throwing: RuntimeFailure.cancelled)
        }
    }
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: residentBytes, workerBytes: workerBytes, sampledAt: now)
    }
    func unload() async { unloads += 1 }

    func waitUntilEntered(_ id: UUID) async {
        if entered.contains(id) { return }
        await withCheckedContinuation { entryWaiters[id] = $0 }
    }
    func resume(_ id: UUID) { continuations.removeValue(forKey: id)?.resume(returning: output(for: id)) }
    func callIDs() -> [String] { calls }
    func recordedLabels(for id: UUID) -> [String] { labelsByRequest[id] ?? [] }
    func cancelledIDs() -> [String] { cancelled }
    func unloadCount() -> Int { unloads }

    private func output(for request: ClassificationRequest) -> RuntimeClassification {
        RuntimeClassification(requestID: request.requestID,
            scores: request.labels.map { RuntimeScore(labelID: $0.id, value: 0.5) },
            coveredLabels: request.labels.count, truncated: false)
    }
    private func output(for id: UUID) -> RuntimeClassification {
        RuntimeClassification(requestID: id,
            scores: (labelsByRequest[id] ?? []).map { RuntimeScore(labelID: $0, value: 0.5) },
            coveredLabels: labelsByRequest[id]?.count ?? 0, truncated: false)
    }
}
