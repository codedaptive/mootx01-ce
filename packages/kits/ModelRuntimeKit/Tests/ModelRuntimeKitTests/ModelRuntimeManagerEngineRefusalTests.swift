import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

/// An engine refusal ending a backend load or run is resourceDenied (MODELRUNTIMEKIT_SPEC § The compute ladder).
@Test("an engine refusal ending a backend load is resourceDenied")
func engineRefusalLoadFailureIsResourceDenied() async throws {
    try await expectLoadFailure(ModelEngineRefusal(model: "m", reason: "no ANE resources"), expected: .resourceDenied)
}

@Test("an engine refusal on an in-process run is resourceDenied", arguments: ["classify", "generate"])
func anEngineRefusalOnAnInProcessRunIsResourceDenied(_ operation: String) async throws {
    let files = try PackageFiles()
    defer { files.remove() }
    let descriptor = try files.descriptor(revision: "run-refusal", taskKinds: ["classification", "structured-generation"])
    let backend = RefusingRunBackend(packageID: descriptor.packageID)
    let factory = RefusingRunFactory(backend: backend)
    let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .worker, factory: factory)
    try await manager.register(descriptor: descriptor)
    let lease = try await manager.reserve(request: reserve("run-refusal", package: descriptor.packageID, bytes: 0))
    let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
    switch operation {
    case "classify":
        let request = ClassificationRequest(requestID: UUID(), text: "x", labels: [RuntimeLabel(id: "a", text: "A")],
            multiLabel: false, taskRecipe: "fixture", limit: 1, deadline: Date(timeIntervalSinceNow: 60))
        await #expect(throws: RuntimeFailure.resourceDenied) { _ = try await manager.classify(request: request, session: session) }
        await #expect(throws: RuntimeFailure.unsupportedPackage) { _ = try await manager.classify(request: request, session: session) }
    case "generate":
        let request = StructuredGenerationRequest(requestID: UUID(), renderedInput: Data("x".utf8),
            maximumOutputTokens: 1, deadline: Date(timeIntervalSinceNow: 60))
        await #expect(throws: RuntimeFailure.resourceDenied) { _ = try await manager.generate(request: request, session: session) }
        await #expect(throws: RuntimeFailure.unsupportedPackage) { _ = try await manager.generate(request: request, session: session) }
    default:
        Issue.record("unexpected operation \(operation)")
    }
    #expect(await backend.unloadCalls() == 1)
    #expect(!(await manager.status(now: Date()).loadedPackages.contains(descriptor.packageID)))
    #expect(await manager.capabilities().contains { $0.packageID == descriptor.packageID })
    _ = try await manager.session(packageID: descriptor.packageID, reservation: lease)
    #expect(await factory.loadCount() == 2)
    await manager.release(reservation: lease)
}

@Test("a run queued behind a refused run answers unsupportedPackage")
func aRunQueuedBehindARefusedRunAnswersUnsupportedPackage() async throws {
    let files = try PackageFiles()
    defer { files.remove() }
    let descriptor = try files.descriptor()
    let gate = RefusalGate()
    let backend = RefusingRunBackend(packageID: descriptor.packageID, classifyGate: gate)
    let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .worker, factory: RefusingRunFactory(backend: backend))
    try await manager.register(descriptor: descriptor)
    let lease = try await manager.reserve(request: reserve("queued", package: descriptor.packageID, bytes: 0))
    let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
    let first = Task { try await manager.classify(request: refusalClassification(), session: session) }
    let active = await waitForRefusalState { await manager.status(now: Date()).activeRequests == 1 }
    #expect(active, "first request did not become active")
    let second = Task { try await manager.classify(request: refusalClassification(), session: session) }
    let queued = await waitForRefusalState { await manager.status(now: Date()).queuedRequests == 1 }
    #expect(queued, "second request did not queue")
    await gate.open()
    await #expect(throws: RuntimeFailure.resourceDenied) { _ = try await first.value }
    await #expect(throws: RuntimeFailure.unsupportedPackage) { _ = try await second.value }
    await manager.release(reservation: lease)
}

@Test("a refused run holds its charge until the unload returns")
func aRefusedRunHoldsItsChargeUntilTheUnloadReturns() async throws {
    let files = try PackageFiles()
    defer { files.remove() }
    let descriptor = try files.descriptor()
    let gate = RefusalGate()
    let backend = RefusingRunBackend(packageID: descriptor.packageID, unloadGate: gate)
    let manager = ModelRuntimeManager(limitBytes: 1 << 30, hostPolicy: .worker, factory: RefusingRunFactory(backend: backend))
    try await manager.register(descriptor: descriptor)
    let lease = try await manager.reserve(request: reserve("unloading", package: descriptor.packageID, bytes: 0))
    let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
    let run = Task { try await manager.classify(request: refusalClassification(), session: session) }
    let entered = await waitForRefusalState { await gate.didEnter() }
    #expect(entered, "refusal did not enter unload")
    if entered {
        let status = await manager.status(now: Date())
        #expect(status.loadedPackages.contains(descriptor.packageID))
        await #expect(throws: RuntimeFailure.resourceDenied) {
            _ = try await manager.session(packageID: descriptor.packageID, reservation: lease)
        }
        await manager.release(reservation: lease)
        // The lease's charge is gone; only the unloading package's 100-byte hold remains.
        #expect(await manager.status(now: Date()).reservedBytes == 100)
    } else {
        await manager.release(reservation: lease)
    }
    await gate.open()
    await #expect(throws: RuntimeFailure.resourceDenied) { _ = try await run.value }
    #expect(!(await manager.status(now: Date()).loadedPackages.contains(descriptor.packageID)))
    #expect(await manager.status(now: Date()).reservedBytes == 0)
}

