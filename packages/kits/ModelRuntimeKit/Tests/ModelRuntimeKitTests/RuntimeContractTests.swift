import CryptoKit
import Foundation
import Synchronization
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

@Suite("ModelRuntimeKit lifecycle contracts")
struct RuntimeContractTests {
    @Test("metadata stays unloaded; hashes bind package identity and assets before backend load")
    func metadataAndAssetValidation() async throws {
        let files = try PackageFiles()
        defer { files.remove() }
        let valid = try files.descriptor()
        #expect(try files.descriptor(pathsUnder: "/different/cache/root").packageID == valid.packageID,
            "machine-local asset paths must not alter immutable package identity")
        let changedAsset = ModelAsset(name: "weights.bin", path: files.weightsURL.path,
            sha256: String(repeating: "0", count: 64), bytes: Int64(files.weights.count))
        let staleIdentity = ModelPackageDescriptor(packageID: valid.packageID,
            checkpointRevision: valid.checkpointRevision, assets: [files.tokenizerAsset, changedAsset],
            tokenizerHash: valid.tokenizerHash, architecture: valid.architecture,
            precision: valid.precision, backendABI: valid.backendABI, adapterVersion: valid.adapterVersion,
            supportedTaskKinds: valid.supportedTaskKinds, languages: valid.languages,
            inputLimit: valid.inputLimit, outputLimit: valid.outputLimit,
            installedBytes: valid.installedBytes, estimatedPeakBytes: valid.estimatedPeakBytes)
        do {
            try staleIdentity.validateIdentity()
            Issue.record("changed asset hashes must change immutable package identity")
        } catch let failure as RuntimeFailure {
            #expect(failure == .unsupportedPackage)
        }

        // The descriptor is internally consistent, but the installed bytes have drifted.
        try Data("replaced weights".utf8).write(to: files.weightsURL)
        let factory = ScriptedFactory()
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .worker, factory: factory)
        try await manager.register(descriptor: valid)
        let capabilities = await manager.capabilities()
        #expect(capabilities.contains { $0.packageID == valid.packageID && $0.taskKind == "classification" && $0.lazyReady })
        #expect(await factory.loadCount() == 0)

        let lease = try await manager.reserve(request: reserve("estate-metadata", package: valid.packageID, bytes: 10))
        do {
            _ = try await manager.session(packageID: valid.packageID, reservation: lease)
            Issue.record("asset drift must reject session creation")
        } catch let failure as RuntimeFailure {
            #expect(failure == .assetMismatch)
        }
        #expect(await factory.loadCount() == 0, "validation must precede backend allocation")
        await manager.release(reservation: lease)
    }

    @Test("foreground work passes queued background work; cancellation and deadlines are request-scoped")
    func priorityCancellationAndDeadline() async throws {
        let files = try PackageFiles()
        defer { files.remove() }
        let descriptor = try files.descriptor()
        let backend = ScriptedBackend(blockedIDs: ["active", "foreground"])
        let factory = ScriptedFactory(backend: backend)
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .inline, factory: factory)
        try await manager.register(descriptor: descriptor)
        let activeLease = try await manager.reserve(request: reserve("estate-a", package: descriptor.packageID, bytes: 1,
            priority: .foreground))
        let backgroundLease = try await manager.reserve(request: reserve("estate-b", package: descriptor.packageID, bytes: 1,
            priority: .background))
        let foregroundLease = try await manager.reserve(request: reserve("estate-c", package: descriptor.packageID, bytes: 1,
            priority: .foreground))
        let activeSession = try await manager.session(packageID: descriptor.packageID, reservation: activeLease)
        let backgroundSession = try await manager.session(packageID: descriptor.packageID, reservation: backgroundLease)
        let foregroundSession = try await manager.session(packageID: descriptor.packageID, reservation: foregroundLease)

        let activeRequest = classification("active")
        let backgroundRequest = classification("background")
        let foregroundRequest = classification("foreground")
        let activeTask = Task { try await manager.classify(request: activeRequest, session: activeSession) }
        await backend.waitUntilEntered(activeRequest.requestID)
        let backgroundTask = Task { try await manager.classify(request: backgroundRequest, session: backgroundSession) }
        #expect(await waitForQueued(manager, count: 1))
        let foregroundTask = Task { try await manager.classify(request: foregroundRequest, session: foregroundSession) }
        #expect(await waitForQueued(manager, count: 2))

        await manager.cancel(requestID: activeRequest.requestID)
        do {
            _ = try await activeTask.value
            Issue.record("the named active request should be cancelled")
        } catch let failure as RuntimeFailure {
            #expect(failure == .cancelled)
        }
        await backend.waitUntilEntered(foregroundRequest.requestID)
        #expect(await backend.callIDs() == ["active", "foreground"], "foreground request must pass queued background work")

        await manager.cancel(requestID: backgroundRequest.requestID)
        await backend.resume(foregroundRequest.requestID)
        let foregroundResult = try await foregroundTask.value
        #expect(foregroundResult.requestID == foregroundRequest.requestID)
        do {
            _ = try await backgroundTask.value
            Issue.record("cancelling one queued request must not execute it")
        } catch let failure as RuntimeFailure {
            #expect(failure == .cancelled)
        }
        #expect(await backend.cancelledIDs() == ["active"])

        await #expect(throws: RuntimeFailure.deadlineExceeded) {
            _ = try await manager.reserve(request: RuntimeReserveRequest(ownerID: "expired", packageID: descriptor.packageID,
                priority: .foreground, requestBytes: 1, deadline: Date(timeIntervalSince1970: 1)))
        }
        let expired = classification("expired", deadline: Date(timeIntervalSince1970: 1))
        do {
            _ = try await manager.classify(request: expired, session: foregroundSession)
            Issue.record("expired requests must fail before backend execution")
        } catch let failure as RuntimeFailure {
            #expect(failure == .deadlineExceeded)
        }
        #expect(await backend.callIDs() == ["active", "foreground"])
        for lease in [activeLease, backgroundLease, foregroundLease] {
            await manager.release(reservation: lease)
        }
    }

    /// A status snapshot must not wait for a backend that is inside a serialized call. The held
    /// backend's sampler and its inference both wait on one gate, so a status that awaited the
    /// sampler would block until the watchdog opens the gate.
    @Test("status does not wait for a backend held inside generate; the held backend is unobserved and the idle backend is summed")
    func statusDoesNotWaitForABackendHeldInsideGenerate() async throws {
        let files = try PackageFiles()
        defer { files.remove() }
        let heldDescriptor = try files.descriptor(revision: "fixture-held", taskKinds: ["structured-generation"])
        let idleDescriptor = try files.descriptor()
        let gate = InferenceGate()
        defer { gate.release() }
        let held = HeldInferenceBackend(gate: gate, residentBytes: 5, workerBytes: 7)
        let idle = SampledBackend(residentBytes: 80, workerBytes: 120)
        let factory = PerPackageFactory(backends: [heldDescriptor.packageID: held, idleDescriptor.packageID: idle])
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .worker, factory: factory)
        try await manager.register(descriptor: heldDescriptor)
        try await manager.register(descriptor: idleDescriptor)
        let heldLease = try await manager.reserve(request: reserve("estate-held", package: heldDescriptor.packageID, bytes: 10))
        let idleLease = try await manager.reserve(request: reserve("estate-idle", package: idleDescriptor.packageID, bytes: 10))
        let heldSession = try await manager.session(packageID: heldDescriptor.packageID, reservation: heldLease)
        _ = try await manager.session(packageID: idleDescriptor.packageID, reservation: idleLease)
        let generation = try await startHeldGeneration(manager, session: heldSession, backend: held)

        let snapshot = await statusRacingGate(manager, gate: gate)
        #expect(!snapshot.watchdogFired, "status waited for the held backend; the watchdog had to open the gate")
        #expect(snapshot.returnedBeforeRelease, "status must return while the held backend's inference is still running")
        #expect(snapshot.status.observedResidentBytes == 80 && snapshot.status.observedWorkerBytes == 120,
            "the observed totals are the idle backend's sample alone")
        #expect(snapshot.status.unobservedBackends == 1,
            "the busy backend has no observation, so it is counted as unobserved")
        #expect(await held.samplerCalls() == 0, "a backend inside a serialized call must not be sampled")
        #expect(await idle.samplerCalls() == 1)
        #expect(snapshot.status.physicalCopies == 2
            && Set(snapshot.status.loadedPackages) == [heldDescriptor.packageID, idleDescriptor.packageID],
            "a busy backend stays in the loaded set")
        #expect(snapshot.status.activeRequests == 1)

        gate.release()
        _ = try await generation.value
        let after = await manager.status(now: Date())
        #expect(after.observedResidentBytes == 85 && after.observedWorkerBytes == 127,
            "once released, the held backend's 5 and 7 join the idle backend's 80 and 120")
        #expect(after.unobservedBackends == 0, "once released, every loaded backend is observed")
        #expect(await held.samplerCalls() == 1)
        #expect(after.activeRequests == 0)
        await manager.release(reservation: heldLease)
        await manager.release(reservation: idleLease)
    }

    /// A status taken while the only loaded backend is inside a call has no measurement to sum.
    /// Its totals are unknown, which is not the same as zero.
    @Test("status with every loaded backend busy reports unknown bytes, not zero")
    func statusWithEveryLoadedBackendBusyReportsUnknownNotZero() async throws {
        let files = try PackageFiles()
        defer { files.remove() }
        let descriptor = try files.descriptor(revision: "fixture-held", taskKinds: ["structured-generation"])
        let gate = InferenceGate()
        defer { gate.release() }
        let backend = HeldInferenceBackend(gate: gate, residentBytes: 5, workerBytes: 7)
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .worker,
            factory: PerPackageFactory(backends: [descriptor.packageID: backend]))
        try await manager.register(descriptor: descriptor)
        let lease = try await manager.reserve(request: reserve("estate-held", package: descriptor.packageID, bytes: 10))
        let session = try await manager.session(packageID: descriptor.packageID, reservation: lease)
        let generation = try await startHeldGeneration(manager, session: session, backend: backend)

        let snapshot = await statusRacingGate(manager, gate: gate)
        #expect(!snapshot.watchdogFired, "status waited for the busy backend; the watchdog had to open the gate")
        #expect(snapshot.returnedBeforeRelease, "status must return while the busy backend's inference is still running")
        #expect(snapshot.status.observedResidentBytes == nil && snapshot.status.observedWorkerBytes == nil,
            "no observed backend means no total: nil, not 0")
        #expect(snapshot.status.unobservedBackends == 1,
            "the only loaded backend is busy, so it is counted as unobserved")
        #expect(snapshot.status.physicalCopies == 1)
        #expect(await backend.samplerCalls() == 0, "a backend inside a serialized call must not be sampled")

        gate.release()
        _ = try await generation.value
        await manager.release(reservation: lease)
    }

    /// A sampler that returns no value for either field leaves both totals unknown and the backend
    /// unobserved. A sampler that measures only resident bytes is observed: its resident bytes count,
    /// and worker bytes stay unknown.
    @Test("status counts a sampler that returns nothing as unobserved, and sums a resident-only sample")
    func statusCountsASamplerThatReturnsNothingAsUnobserved() async throws {
        let silent = try await statusOfSingleSampler(residentBytes: nil, workerBytes: nil)
        #expect(silent.observedResidentBytes == nil && silent.observedWorkerBytes == nil,
            "a sample with neither field leaves both totals unknown")
        #expect(silent.physicalCopies == 1)
        #expect(silent.unobservedBackends == 1, "a sampler that returns nothing leaves its backend unobserved")

        let residentOnly = try await statusOfSingleSampler(residentBytes: 42, workerBytes: nil)
        #expect(residentOnly.observedResidentBytes == 42 && residentOnly.observedWorkerBytes == nil,
            "a resident-only sample is observed: its resident bytes count and worker stays unknown")
        #expect(residentOnly.unobservedBackends == 0, "a sample with either field present is observed")
    }
}

/// Admission unloads idle backends, least recently used first, only as many as
/// the reserve needs, and only when those unloads make it fit. A reserve no idle
/// unload can fit is refused and unloads nothing. A leased backend is never unloaded.
@Suite("Runtime admission unloads idle backends")
struct RuntimeIdleAdmissionTests {
    /// Load `package` through one lease, release it, and let the clock move
    /// so the next package's last use is later.
    private func loadAndRelease(_ manager: ModelRuntimeManager, _ package: String) async throws {
        let lease = try await manager.reserve(request: reserve("estate", package: package, bytes: 0))
        _ = try await manager.session(packageID: package, reservation: lease)
        await manager.release(reservation: lease)
        try await Task.sleep(nanoseconds: 5_000_000)
    }

    @Test("a reserve that does not fit unloads the least recently used idle backend, only as many as it needs")
    func unloadsLeastRecentlyUsedIdle() async throws {
        let files = try PackageFiles()
        defer { files.remove() }
        let (a, b, c) = (try files.descriptor(revision: "fixture-a"), try files.descriptor(revision: "fixture-b"),
                         try files.descriptor(revision: "fixture-c"))
        let backend = ScriptedBackend()
        let manager = ModelRuntimeManager(limitBytes: 250, hostPolicy: .worker,
            factory: ScriptedFactory(backend: backend), idleSeconds: 600)
        for descriptor in [a, b, c] { try await manager.register(descriptor: descriptor) }
        try await loadAndRelease(manager, a.packageID)
        try await loadAndRelease(manager, b.packageID)
        // A and B are idle (200 charged); C's 100 is 50 over, so A, used first, is unloaded and B stays.
        let lease = try await manager.reserve(request: reserve("estate", package: c.packageID, bytes: 0))
        #expect(await backend.unloadCount() == 1)
        #expect(await manager.status(now: Date()).loadedPackages == [b.packageID])
        await manager.release(reservation: lease)
    }

    @Test("a reserve no idle unload can fit is refused, unloads nothing, and a leased backend is never unloaded")
    func refusesWithoutUnloading() async throws {
        let files = try PackageFiles()
        defer { files.remove() }
        let (a, b) = (try files.descriptor(revision: "fixture-a"), try files.descriptor(revision: "fixture-b"))
        let backend = ScriptedBackend()
        let manager = ModelRuntimeManager(limitBytes: 250, hostPolicy: .worker,
            factory: ScriptedFactory(backend: backend), idleSeconds: 600)
        for descriptor in [a, b] { try await manager.register(descriptor: descriptor) }
        try await loadAndRelease(manager, a.packageID)
        // A idle (100) + B (100) + 151 scratch is 101 over; unloading A frees only 100.
        await #expect(throws: RuntimeFailure.resourceDenied) {
            _ = try await manager.reserve(request: reserve("estate", package: b.packageID, bytes: 151))
        }
        #expect(await backend.unloadCount() == 0)
        #expect(await manager.status(now: Date()).loadedPackages == [a.packageID])
        // A leased (100) + B (100) + 51 scratch is 1 over, and the only loaded backend is leased.
        let held = try await manager.reserve(request: reserve("estate", package: a.packageID, bytes: 0))
        await #expect(throws: RuntimeFailure.resourceDenied) {
            _ = try await manager.reserve(request: reserve("estate", package: b.packageID, bytes: 51))
        }
        #expect(await backend.unloadCount() == 0)
        await manager.release(reservation: held)
    }
}

private func classification(_ text: String,
                            labels: [(String, String)] = [("label", "Label")],
                            deadline: Date = Date(timeIntervalSinceNow: 60)) -> ClassificationRequest {
    ClassificationRequest(requestID: UUID(), text: text,
        labels: labels.map { RuntimeLabel(id: $0.0, text: $0.1) }, multiLabel: true,
        taskRecipe: "p08-scripted", limit: labels.count, deadline: deadline)
}

private func waitForQueued(_ manager: ModelRuntimeManager, count: Int) async -> Bool {
    let deadline = Date(timeIntervalSinceNow: 5)
    while Date() < deadline {
        if await manager.status(now: Date()).queuedRequests >= count { return true }
        await Task.yield()
    }
    return false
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

/// Takes `status(now:)` while the held backend's gate is closed. The snapshot runs in its own task
/// and a watchdog opens the gate after 3 seconds. The watchdog exists only so a status that blocks
/// cannot hang the test. On a passing run status returns first and the watchdog is cancelled before
/// its sleep ends, so the sleep never completes. The result says whether status returned while the
/// gate was still closed, and whether the watchdog had to open it.
private func statusRacingGate(_ manager: ModelRuntimeManager, gate: InferenceGate) async -> GatedStatus {
    let snapshot = Task { () -> (RuntimeStatus, Bool) in
        let status = await manager.status(now: Date())
        return (status, gate.isOpen)
    }
    let watchdog = Task {
        do { try await Task.sleep(for: .seconds(3)) } catch { return }
        gate.expire()
    }
    let (status, openAtReturn) = await snapshot.value
    watchdog.cancel()
    await watchdog.value
    return GatedStatus(status: status, returnedBeforeRelease: !openAtReturn, watchdogFired: gate.expiredByWatchdog)
}

/// What `statusRacingGate` observed: the snapshot, whether it returned before the gate opened,
/// and whether the watchdog opened the gate.
private struct GatedStatus {
    let status: RuntimeStatus
    let returnedBeforeRelease: Bool
    let watchdogFired: Bool
}

/// Starts `generate` on `session` in its own task and returns once the held backend has entered it.
/// A call that fails before it reaches the backend settles the wait, so the test fails at the
/// `#require` below instead of hanging.
private func startHeldGeneration(_ manager: ModelRuntimeManager, session: RuntimeSession,
                                 backend: HeldInferenceBackend) async throws -> Task<RuntimeGeneration, Error> {
    let request = StructuredGenerationRequest(requestID: UUID(), renderedInput: Data("held".utf8),
        maximumOutputTokens: 8, deadline: Date(timeIntervalSinceNow: 60))
    let generation = Task { () async throws -> RuntimeGeneration in
        do { return try await manager.generate(request: request, session: session) }
        catch { await backend.settle(); throw error }
    }
    await backend.waitUntilEntered()
    let entered = await backend.didEnter()
    try #require(entered, "generate must reach the held backend")
    return generation
}

/// Loads one classification package whose sampler answers `residentBytes` and `workerBytes`, and
/// returns the status while its lease is still held. The package is loaded and not busy.
private func statusOfSingleSampler(residentBytes: Int64?, workerBytes: Int64?) async throws -> RuntimeStatus {
    let files = try PackageFiles()
    defer { files.remove() }
    let descriptor = try files.descriptor()
    let backend = SampledBackend(residentBytes: residentBytes, workerBytes: workerBytes)
    let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .worker,
        factory: PerPackageFactory(backends: [descriptor.packageID: backend]))
    try await manager.register(descriptor: descriptor)
    let lease = try await manager.reserve(request: reserve("estate-sampler", package: descriptor.packageID, bytes: 10))
    _ = try await manager.session(packageID: descriptor.packageID, reservation: lease)
    let status = await manager.status(now: Date())
    await manager.release(reservation: lease)
    return status
}

/// A one-shot gate that holds a fixture backend's calls open. `wait()` suspends until the gate opens.
/// `release()` is synchronous so a test can call it from `defer` on every path. `expire()` is the
/// watchdog's release, and it records that the test had to give up waiting.
private final class InferenceGate: Sendable {
    private struct State {
        var open = false
        var expired = false
        var waiters: [CheckedContinuation<Void, Never>] = []
    }
    private let state = Mutex(State())

    var isOpen: Bool { state.withLock { $0.open } }
    var expiredByWatchdog: Bool { state.withLock { $0.expired } }

    func wait() async {
        await withCheckedContinuation { (continuation: CheckedContinuation<Void, Never>) in
            let alreadyOpen = state.withLock { gate -> Bool in
                if gate.open { return true }
                gate.waiters.append(continuation)
                return false
            }
            if alreadyOpen { continuation.resume() }
        }
    }
    func release() { openGate(expired: false) }
    func expire() { openGate(expired: true) }

    private func openGate(expired: Bool) {
        let pending = state.withLock { gate -> [CheckedContinuation<Void, Never>] in
            if expired { gate.expired = true }
            gate.open = true
            let waiters = gate.waiters
            gate.waiters = []
            return waiters
        }
        for continuation in pending { continuation.resume() }
    }
}

/// A backend whose sampler and inference both wait on `gate`: the hazard that a sampler cannot answer
/// while inference runs. `generate` records its entry before it waits, so a test waits on that event
/// rather than sleeping. Cancellation does not end the call; only the gate does.
private actor HeldInferenceBackend: ModelRuntimeBackend {
    private let gate: InferenceGate
    private let residentBytes: Int64
    private let workerBytes: Int64
    private var entered = false
    private var settled = false
    private var entryWaiters: [CheckedContinuation<Void, Never>] = []
    private var samples = 0

    init(gate: InferenceGate, residentBytes: Int64, workerBytes: Int64) {
        self.gate = gate; self.residentBytes = residentBytes; self.workerBytes = workerBytes
    }

    /// This fixture serves structured generation only; the manager never routes classification here.
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        throw RuntimeFailure.inferenceFailed
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        entered = true
        for waiter in entryWaiters { waiter.resume() }
        entryWaiters = []
        await gate.wait()
        return RuntimeGeneration(bytes: request.renderedInput, stopReason: "held", inputTokens: 1, outputTokens: 1)
    }
    /// The held call ignores cancellation; only the gate ends it.
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        samples += 1
        await gate.wait()
        return RuntimeMemorySample(residentBytes: residentBytes, workerBytes: workerBytes, sampledAt: now)
    }
    func unload() async {}

    /// Returns once `generate` has entered this backend, or once `settle()` has run without it.
    func waitUntilEntered() async {
        if entered || settled { return }
        await withCheckedContinuation { entryWaiters.append($0) }
    }
    /// Ends any wait on entry, now or later. A `generate` that failed before reaching this backend
    /// calls it, so the waiter in `startHeldGeneration` never hangs; the caller then checks `didEnter()`.
    func settle() {
        settled = true
        for waiter in entryWaiters { waiter.resume() }
        entryWaiters = []
    }
    func didEnter() -> Bool { entered }
    func samplerCalls() -> Int { samples }
}

/// Typed load failures retain their reason; untyped failures remain unavailable.
@Test("backend load failures preserve their typed reason", arguments: [
    RuntimeFailure.assetMismatch, .unsupportedPackage, .inferenceFailed
])
func loadFailurePreservesTypedReason(_ failure: RuntimeFailure) async throws {
    try await expectLoadFailure(failure, expected: failure)
}

@Test("an untyped backend load failure is unavailableBackend")
func untypedLoadFailureIsUnavailableBackend() async throws {
    struct Other: Error {}
    try await expectLoadFailure(Other(), expected: .unavailableBackend)
}

