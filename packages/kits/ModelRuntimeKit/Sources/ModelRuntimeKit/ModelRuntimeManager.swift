// Kept whole past 150 lines: its members use the actor's private state.
import Foundation

/// One process owner injects this actor into feature factories in every estate.
public actor ModelRuntimeManager {
    private struct Registered { let descriptor: ModelPackageDescriptor; var paused: Bool }
    private struct Lease { let value: RuntimeReservation; var sessions: Set<UUID> }
    private struct Loaded { let backend: any ModelRuntimeBackend; var lastUse: Date }
    private struct Waiter {
        let packageID: String; let requestID: UUID; let priority: RuntimePriority
        let continuation: CheckedContinuation<Void, Error>
    }
    private var limitBytes: Int64
    public let hostPolicy: RuntimeHostPolicy
    private let factory: any ModelRuntimeBackendFactory
    private let idleSeconds: TimeInterval
    private var registered: [String: Registered] = [:]
    private var leases: [UUID: Lease] = [:]
    private var sessions: [UUID: RuntimeSession] = [:]
    private var loaded: [String: Loaded] = [:]
    private var loading: [String: Task<any ModelRuntimeBackend, Error>] = [:]
    private var busy: Set<String> = []
    private var active: [UUID: String] = [:]
    private var requestSessions: [UUID: UUID] = [:]
    private var cancelled: Set<UUID> = []
    private var waiters: [Waiter] = []
    private var queueDeadlines: [UUID: Task<Void, Never>] = [:]
    private var unloading: Set<String> = []
    /// Sessions acquired before an engine refusal dropped their package's backend.
    private var dropped: Set<UUID> = []
    private var idleWakeups: [String: Task<Void, Never>] = [:]
    private var idleEpochs: [String: UInt64] = [:]
    private var externalAllocations: [String: ExternalRuntimeAllocation] = [:]
    private var adapterCharges: [String: Int64] = [:]

    /// Creates a manager that admits models within `limitBytes`. `hostPolicy` is
    /// recorded on every session it creates. `factory` loads a backend the first
    /// time a session needs a package that is not loaded. `idleSeconds` is how long
    /// a loaded backend may stay unleased before `releaseIdle(now:)` unloads it. The
    /// initializer stores these values without validating them; `setMemoryBudget(bytes:)`
    /// is the validated way to change the budget.
    public init(limitBytes: Int64, hostPolicy: RuntimeHostPolicy, factory: any ModelRuntimeBackendFactory,
                idleSeconds: TimeInterval = 60) {
        self.limitBytes = limitBytes; self.hostPolicy = hostPolicy
        self.factory = factory; self.idleSeconds = idleSeconds
    }

    /// Reconfiguration is atomic with admission. Never evicts an active lease.
    public func setMemoryBudget(bytes: Int64) throws {
        guard bytes > 0, bytes >= accountedBytes() else { throw RuntimeFailure.resourceDenied }
        limitBytes = bytes
    }

    /// The process memory budget in bytes: the value given to `init`, or the last
    /// value `setMemoryBudget(bytes:)` accepted.
    public func memoryBudgetBytes() -> Int64 { limitBytes }

    /// Registers a package so it can be admitted. A new registration starts unpaused.
    /// Registering a descriptor identical to the one already held changes nothing.
    /// Asset files are not read here; `session(packageID:reservation:)` checks them
    /// before it loads a backend.
    ///
    /// - Throws: `RuntimeFailure.unsupportedPackage` when `validateIdentity()` fails,
    ///   or when a different descriptor is already registered under `packageID`.
    public func register(descriptor: ModelPackageDescriptor) throws {
        try descriptor.validateIdentity()
        if let existing = registered[descriptor.packageID] {
            guard existing.descriptor == descriptor else { throw RuntimeFailure.unsupportedPackage }
            return
        }
        registered[descriptor.packageID] = Registered(descriptor: descriptor, paused: false)
    }

    /// Adds an externally hosted engine to the memory accounting under `allocation.id`.
    /// Its charge is the larger of `estimatedPeakBytes` and its observed bytes, where
    /// the observed bytes are resident bytes plus worker bytes unless `workerIncluded`
    /// is set.
    ///
    /// - Throws: `RuntimeFailure.unsupportedPackage` when the id is already registered,
    ///   when the id or owner is empty, when `estimatedPeakBytes` is not positive, when
    ///   an observed value is negative, when `sampledAt` is set without an observed value
    ///   or an observed value has no `sampledAt`, or when `workerIncluded` is set without
    ///   `observedWorkerBytes`. `RuntimeFailure.resourceDenied` when the charge exceeds
    ///   the budget, or when the accounted total plus the charge would.
    public func registerExternalAllocation(_ allocation: ExternalRuntimeAllocation) throws {
        guard externalAllocations[allocation.id] == nil else { throw RuntimeFailure.unsupportedPackage }
        try validateExternal(allocation)
        let charge = Self.externalCharge(allocation)
        guard charge <= limitBytes, accountedBytes() <= limitBytes - charge else {
            throw RuntimeFailure.resourceDenied
        }
        externalAllocations[allocation.id] = allocation
    }

    /// Replaces the record for an existing `allocation.id`. The new record is validated
    /// as `registerExternalAllocation(_:)` validates a new one.
    ///
    /// - Throws: `RuntimeFailure.unsupportedPackage` when no record has that id, when the
    ///   owner differs from the registered owner, or when validation fails.
    ///   `RuntimeFailure.resourceDenied` when the charge grows and the increase would
    ///   exceed the budget. A charge that stays the same or shrinks is never refused.
    public func updateExternalAllocation(_ allocation: ExternalRuntimeAllocation) throws {
        guard let prior = externalAllocations[allocation.id], prior.ownerID == allocation.ownerID else {
            throw RuntimeFailure.unsupportedPackage
        }
        try validateExternal(allocation)
        let oldCharge = Self.externalCharge(prior)
        let newCharge = Self.externalCharge(allocation)
        if newCharge > oldCharge {
            let increase = newCharge - oldCharge
            guard increase <= limitBytes, accountedBytes() <= limitBytes - increase else {
                throw RuntimeFailure.resourceDenied
            }
        }
        externalAllocations[allocation.id] = allocation
    }

    /// Removes the external record for `id`. An unknown id does nothing and does not throw.
    public func releaseExternalAllocation(id: String) { externalAllocations[id] = nil }

    func chargeAdapter(id: String, bytes: Int64) throws {
        guard !id.isEmpty, bytes > 0, adapterCharges[id] == nil else { throw RuntimeFailure.unsupportedPackage }
        guard bytes <= limitBytes, accountedBytes() <= limitBytes - bytes else { throw RuntimeFailure.resourceDenied }
        adapterCharges[id] = bytes
    }

    func releaseAdapterCharge(id: String) { adapterCharges[id] = nil }

    private func validateExternal(_ allocation: ExternalRuntimeAllocation) throws {
        guard !allocation.id.isEmpty, !allocation.ownerID.isEmpty, allocation.estimatedPeakBytes > 0,
              allocation.observedResidentBytes.map({ $0 >= 0 }) ?? true,
              allocation.observedWorkerBytes.map({ $0 >= 0 }) ?? true,
              (allocation.sampledAt != nil) == (allocation.observedResidentBytes != nil || allocation.observedWorkerBytes != nil),
              !allocation.workerIncluded || allocation.observedWorkerBytes != nil else {
            throw RuntimeFailure.unsupportedPackage
        }
    }

    private static func externalCharge(_ allocation: ExternalRuntimeAllocation) -> Int64 {
        let observed = (allocation.observedResidentBytes ?? 0).addingReportingOverflow(
            allocation.workerIncluded ? 0 : (allocation.observedWorkerBytes ?? 0))
        return max(allocation.estimatedPeakBytes, observed.overflow ? Int64.max : observed.partialValue)
    }

    private func cancelIdleWakeup(_ packageID: String) {
        let previousWakeup = idleWakeups.removeValue(forKey: packageID)
        previousWakeup?.cancel()
        idleEpochs[packageID, default: 0] &+= 1
    }

    private func scheduleIdleWakeup(_ packageID: String) {
        guard let entry = loaded[packageID], loading[packageID] == nil,
              !unloading.contains(packageID), !busy.contains(packageID),
              !leases.values.contains(where: { $0.value.packageID == packageID }) else { return }
        cancelIdleWakeup(packageID)
        let epoch = idleEpochs[packageID, default: 0]
        let delay = max(0, entry.lastUse.addingTimeInterval(idleSeconds).timeIntervalSinceNow)
        let wakeup = Task { [weak self] in
            do { try await Task.sleep(for: .seconds(delay)) } catch { return }
            await self?.idleWake(packageID, epoch: epoch)
        }
        idleWakeups[packageID] = wakeup
    }

    private func idleWake(_ packageID: String, epoch: UInt64) async {
        guard idleEpochs[packageID] == epoch else { return }
        idleWakeups[packageID] = nil
        await releaseIdle(now: Date())
        // A clock adjustment or a finish just before the wake can move the
        // deadline; retain one wake for that same package if still eligible.
        if loaded[packageID] != nil { scheduleIdleWakeup(packageID) }
    }

    /// Pauses or resumes admission for a registered package. A paused package keeps its
    /// registration and its loaded backend. `session(packageID:reservation:)` refuses it,
    /// and `capabilities()` reports it as paused.
    ///
    /// - Throws: `RuntimeFailure.unsupportedPackage` when `packageID` is not registered.
    public func setPaused(_ paused: Bool, packageID: String) throws {
        guard var entry = registered[packageID] else { throw RuntimeFailure.unsupportedPackage }
        entry.paused = paused; registered[packageID] = entry
    }

    /// Reports one capability for each registered package and each of its supported task
    /// kinds, sorted by package ID and then task kind. Only registration metadata is read,
    /// so no backend is loaded. Every entry reports `supported` and `configured` as true.
    /// A paused package reports `eligibilityReason` "paused" and `lazyReady` false.
    public func capabilities() -> [RuntimeCapability] {
        registered.values.flatMap { entry in
            entry.descriptor.supportedTaskKinds.sorted().map { task in
                RuntimeCapability(packageID: entry.descriptor.packageID, taskKind: task,
                    supported: true, eligibilityReason: entry.paused ? "paused" : nil,
                    configured: true, lazyReady: !entry.paused)
            }
        }.sorted { ($0.packageID, $0.taskKind) < ($1.packageID, $1.taskKind) }
    }

    private func accountedBytes() -> Int64 {
        let residentPackages = Set(loaded.keys).union(loading.keys).union(leases.values.map { $0.value.packageID })
        let resident = residentPackages.reduce(Int64(0)) { $0 + (registered[$1]?.descriptor.estimatedPeakBytes ?? 0) }
        let scratch = leases.values.reduce(Int64(0)) { $0 + $1.value.reservedBytes }
        let external = externalAllocations.values.reduce(Int64(0)) {
            $0 + max($1.estimatedPeakBytes,
                     ($1.observedResidentBytes ?? 0) + ($1.workerIncluded ? 0 : ($1.observedWorkerBytes ?? 0)))
        }
        return resident + scratch + external + adapterCharges.values.reduce(0, +)
    }

    /// Admit `request` against the process budget. When it does not fit, the
    /// idle backends (loaded, no lease, not busy, neither loading nor
    /// unloading) are unloaded least recently used first, only as many as the
    /// request needs: an idle backend's charge is held past its use, and a
    /// request that needs the memory takes precedence over keeping it warm.
    /// When even every idle backend would not make room, nothing is unloaded
    /// and the request is `resourceDenied`.
    public func reserve(request: RuntimeReserveRequest) async throws -> RuntimeReservation {
        var overBy = try admissionShortfall(request)
        if overBy > 0 {
            let victims = idleVictims(covering: overBy, excluding: request.packageID)
            guard !victims.isEmpty else { throw RuntimeFailure.resourceDenied }
            // Fenced as `releaseIdle` fences: each stays charged (still in
            // `loaded`) until its unload returns, so the room is real before
            // it is granted, and no session can open on it meanwhile.
            for package in victims { cancelIdleWakeup(package); unloading.insert(package) }
            let backends = victims.compactMap { loaded[$0]?.backend }
            for backend in backends { await backend.unload() }
            // Every victim is freed at once, with no suspension before the
            // re-check below, so no other call can take the room between them.
            for package in victims { loaded[package] = nil; unloading.remove(package) }
            // The actor ran other calls while the backends unloaded: admit afresh.
            overBy = try admissionShortfall(request)
            guard overBy <= 0 else { throw RuntimeFailure.resourceDenied }
        }
        let lease = RuntimeReservation(leaseID: UUID(), ownerID: request.ownerID,
            packageID: request.packageID, priority: request.priority,
            reservedBytes: request.requestBytes, deadline: request.deadline)
        leases[lease.leaseID] = Lease(value: lease, sessions: [])
        cancelIdleWakeup(request.packageID)
        return lease
    }

    /// How many bytes `request` is over the budget (zero or less: it fits),
    /// after its admission checks. The package's own charge counts unless it
    /// is already loaded, loading or leased; a sum past `Int64.max` is
    /// `Int64.max` over.
    private func admissionShortfall(_ request: RuntimeReserveRequest) throws -> Int64 {
        guard let entry = registered[request.packageID], !entry.paused else { throw RuntimeFailure.unsupportedPackage }
        guard !unloading.contains(request.packageID) else { throw RuntimeFailure.resourceDenied }
        guard !request.ownerID.isEmpty, request.requestBytes >= 0, request.deadline > Date() else {
            throw RuntimeFailure.deadlineExceeded
        }
        let base = loaded[request.packageID] == nil && loading[request.packageID] == nil &&
            !leases.values.contains(where: { $0.value.packageID == request.packageID })
            ? entry.descriptor.estimatedPeakBytes : 0
        let (withBase, baseOverflow) = accountedBytes().addingReportingOverflow(base)
        let (needed, requestOverflow) = withBase.addingReportingOverflow(request.requestBytes)
        return baseOverflow || requestOverflow ? Int64.max : needed - limitBytes
    }

    /// The idle backends to unload so `shortfall` bytes come free, least
    /// recently used first (ties by package ID, so the choice is
    /// deterministic), never `packageID` itself; empty when every idle
    /// backend together frees less than `shortfall`.
    private func idleVictims(covering shortfall: Int64, excluding packageID: String) -> [String] {
        let idle = loaded.filter { package, _ in
            package != packageID && loading[package] == nil && !unloading.contains(package)
                && !busy.contains(package) && !leases.values.contains(where: { $0.value.packageID == package })
        }.sorted { ($0.value.lastUse, $0.key) < ($1.value.lastUse, $1.key) }
        var freed: Int64 = 0
        var victims: [String] = []
        for (package, _) in idle {
            victims.append(package)
            let (sum, overflow) = freed.addingReportingOverflow(registered[package]?.descriptor.estimatedPeakBytes ?? 0)
            freed = overflow ? Int64.max : sum
            if freed >= shortfall { return victims }
        }
        return []
    }

    /// Open a session on `packageID` under `reservation`, loading the backend when it is not resident.
    ///
    /// The reservation must be the live lease for this package and the package registered and not paused.
    /// Assets are validated before the factory loads them and again after, so a file changed during the
    /// load fails with `.assetMismatch`. A `RuntimeFailure` the factory's load throws is rethrown unchanged;
    /// an engine refusal (`ModelEngineRefusal`) is `.resourceDenied`; any other load error becomes
    /// `.unavailableBackend`. Throws `.resourceDenied` while the package is
    /// unloading, `.unsupportedPackage` for a stale or mismatched reservation, `.deadlineExceeded` once the
    /// reservation's deadline has passed and `.cancelled` if the lease is released during the load.
    public func session(packageID: String, reservation: RuntimeReservation) async throws -> RuntimeSession {
        guard !unloading.contains(packageID) else { throw RuntimeFailure.resourceDenied }
        guard let lease = leases[reservation.leaseID], lease.value == reservation,
              packageID == reservation.packageID, let entry = registered[packageID], !entry.paused else {
            throw RuntimeFailure.unsupportedPackage
        }
        guard reservation.deadline > Date() else { throw RuntimeFailure.deadlineExceeded }
        if loaded[packageID] == nil {
            try entry.descriptor.validateAssets()
            let task: Task<any ModelRuntimeBackend, Error>
            if let current = loading[packageID] { task = current }
            else {
                let descriptor = entry.descriptor
                task = Task {
                    let backend = try await factory.load(descriptor: descriptor)
                    // The files verified above are the files the backend read:
                    // a file changed while the backend loaded or compiled it
                    // fails this second check, and the backend is never used.
                    do { try descriptor.validateAssets() } catch {
                        await backend.unload()
                        throw PostLoadAssetMismatch()
                    }
                    return backend
                }
                loading[packageID] = task
            }
            do {
                let backend = try await task.value
                loaded[packageID] = Loaded(backend: backend, lastUse: Date())
                loading[packageID] = nil
                if !leases.values.contains(where: { $0.value.packageID == packageID }) {
                    scheduleIdleWakeup(packageID)
                }
            } catch is PostLoadAssetMismatch {
                loading[packageID] = nil
                throw RuntimeFailure.assetMismatch
            } catch let failure as RuntimeFailure {
                loading[packageID] = nil
                throw failure
            } catch let refusal as ModelEngineRefusal {
                loading[packageID] = nil
                throw refusal.runtimeFailure
            } catch {
                loading[packageID] = nil
                throw RuntimeFailure.unavailableBackend
            }
        }
        guard let stillLeased = leases[reservation.leaseID], stillLeased.value == reservation else {
            throw RuntimeFailure.cancelled
        }
        guard reservation.deadline > Date() else { throw RuntimeFailure.deadlineExceeded }
        let session = RuntimeSession(sessionID: UUID(), packageID: packageID, host: hostPolicy)
        sessions[session.sessionID] = session
        leases[reservation.leaseID]?.sessions.insert(session.sessionID)
        return session
    }

    private func acquire(_ packageID: String, requestID: UUID, sessionID: UUID,
                         priority: RuntimePriority, deadline: Date) async throws {
        guard requestSessions[requestID] == nil else { throw RuntimeFailure.inferenceFailed }
        requestSessions[requestID] = sessionID
        if busy.contains(packageID) {
            do {
                try await withCheckedThrowingContinuation { (continuation: CheckedContinuation<Void, Error>) in
                    waiters.append(Waiter(packageID: packageID, requestID: requestID,
                        priority: priority, continuation: continuation))
                    queueDeadlines[requestID] = Task { [weak self] in
                        let delay = max(0, deadline.timeIntervalSinceNow)
                        do { try await Task.sleep(for: .seconds(delay)) } catch { return }
                        await self?.removeQueued(requestID: requestID, error: .deadlineExceeded)
                    }
                }
            } catch {
                requestSessions[requestID] = nil
                cancelled.remove(requestID)
                throw error
            }
        } else { busy.insert(packageID) }
        if cancelled.remove(requestID) != nil || sessions[sessionID] == nil {
            finish(packageID, requestID: requestID); throw RuntimeFailure.cancelled
        }
        active[requestID] = packageID
    }

    private func finish(_ packageID: String, requestID: UUID) {
        queueDeadlines.removeValue(forKey: requestID)?.cancel()
        active[requestID] = nil
        requestSessions[requestID] = nil
        loaded[packageID]?.lastUse = Date()
        if let index = waiters.indices.filter({ waiters[$0].packageID == packageID })
            .min(by: { lhs, rhs in
                let a = waiters[lhs].priority == .foreground ? 0 : 1
                let b = waiters[rhs].priority == .foreground ? 0 : 1
                return (a, lhs) < (b, rhs)
            }) {
            let waiter = waiters.remove(at: index)
            queueDeadlines.removeValue(forKey: waiter.requestID)?.cancel()
            waiter.continuation.resume()
        } else {
            busy.remove(packageID)
            scheduleIdleWakeup(packageID)
        }
    }

    public func classify(request: ClassificationRequest, session: RuntimeSession) async throws -> RuntimeClassification {
        guard sessions[session.sessionID] == session, !dropped.contains(session.sessionID),
              let entry = registered[session.packageID], entry.descriptor.supportedTaskKinds.contains("classification"),
              loaded[session.packageID] != nil else { throw RuntimeFailure.unsupportedPackage }
        guard request.deadline > Date() else { throw RuntimeFailure.deadlineExceeded }
        guard request.limit > 0, request.labels.count <= request.limit, !request.labels.isEmpty,
              Set(request.labels.map(\.id)).count == request.labels.count else { throw RuntimeFailure.inferenceFailed }
        guard request.text.utf8.count <= entry.descriptor.inputLimit else { throw RuntimeFailure.requestLimitExceeded }
        let priority = leases.values.first(where: { $0.sessions.contains(session.sessionID) })?.value.priority ?? .background
        try await acquire(session.packageID, requestID: request.requestID,
                          sessionID: session.sessionID, priority: priority, deadline: request.deadline)
        defer { finish(session.packageID, requestID: request.requestID) }
        guard sessions[session.sessionID] == session else { throw RuntimeFailure.cancelled }
        guard request.deadline > Date() else { throw RuntimeFailure.deadlineExceeded }
        // The backend is read again here: a refusal on the run ahead in the queue can
        // have dropped it while this one waited.
        guard !dropped.contains(session.sessionID), let backend = loaded[session.packageID]?.backend else {
            throw RuntimeFailure.unsupportedPackage
        }
        do {
            let output = try await backend.classify(request)
            if cancelled.remove(request.requestID) != nil { throw RuntimeFailure.cancelled }
            if request.deadline <= Date() { throw RuntimeFailure.deadlineExceeded }
            guard output.requestID == request.requestID, output.coveredLabels >= 0,
                  output.coveredLabels <= request.labels.count,
                  output.scores.allSatisfy({ $0.value.isFinite }),
                  output.scores.map(\.labelID) == request.labels.prefix(output.scores.count).map(\.id) else {
                throw RuntimeFailure.inferenceFailed
            }
            return output
        } catch let error as RuntimeFailure { throw error }
        catch let refusal as ModelEngineRefusal {
            await dropRefused(session.packageID)
            throw refusal.runtimeFailure
        } catch { throw RuntimeFailure.inferenceFailed }
    }

    public func generate(request: StructuredGenerationRequest, session: RuntimeSession) async throws -> RuntimeGeneration {
        guard sessions[session.sessionID] == session, !dropped.contains(session.sessionID),
              let entry = registered[session.packageID], entry.descriptor.supportedTaskKinds.contains("structured-generation"),
              loaded[session.packageID] != nil else { throw RuntimeFailure.unsupportedPackage }
        guard request.deadline > Date() else { throw RuntimeFailure.deadlineExceeded }
        guard request.maximumOutputTokens > 0, request.maximumOutputTokens <= entry.descriptor.outputLimit else {
            throw RuntimeFailure.inferenceFailed
        }
        guard request.renderedInput.count <= entry.descriptor.inputLimit else { throw RuntimeFailure.requestLimitExceeded }
        let priority = leases.values.first(where: { $0.sessions.contains(session.sessionID) })?.value.priority ?? .background
        try await acquire(session.packageID, requestID: request.requestID,
                          sessionID: session.sessionID, priority: priority, deadline: request.deadline)
        defer { finish(session.packageID, requestID: request.requestID) }
        guard sessions[session.sessionID] == session else { throw RuntimeFailure.cancelled }
        guard request.deadline > Date() else { throw RuntimeFailure.deadlineExceeded }
        // The backend is read again here: a refusal on the run ahead in the queue can
        // have dropped it while this one waited.
        guard !dropped.contains(session.sessionID), let backend = loaded[session.packageID]?.backend else {
            throw RuntimeFailure.unsupportedPackage
        }
        do {
            let output = try await backend.generate(request)
            if cancelled.remove(request.requestID) != nil { throw RuntimeFailure.cancelled }
            if request.deadline <= Date() { throw RuntimeFailure.deadlineExceeded }
            guard output.inputTokens.map({ $0 >= 0 }) ?? true,
                  output.outputTokens.map({ $0 >= 0 && $0 <= request.maximumOutputTokens }) ?? true else {
                throw RuntimeFailure.inferenceFailed
            }
            return output
        } catch let error as RuntimeFailure { throw error }
        catch let refusal as ModelEngineRefusal {
            await dropRefused(session.packageID)
            throw refusal.runtimeFailure
        } catch { throw RuntimeFailure.inferenceFailed }
    }

    /// Unloads `packageID`'s backend after the engine refused a run on it, though leases
    /// and sessions still name the package. Fenced as `unloadIfIdle` fences: the package
    /// counts as unloading and stays charged until the unload returns. Its registration,
    /// leases and sessions stay; the sessions open now are marked dropped.
    private func dropRefused(_ packageID: String) async {
        cancelIdleWakeup(packageID)
        unloading.insert(packageID)
        dropped.formUnion(sessions.values.filter { $0.packageID == packageID }.map(\.sessionID))
        let backend = loaded[packageID]?.backend
        await backend?.unload()
        loaded[packageID] = nil
        unloading.remove(packageID)
    }

    private func removeQueued(requestID: UUID, error: RuntimeFailure) {
        guard let index = waiters.firstIndex(where: { $0.requestID == requestID }) else { return }
        let waiter = waiters.remove(at: index)
        queueDeadlines.removeValue(forKey: requestID)?.cancel()
        waiter.continuation.resume(throwing: error)
    }

    /// Cancels the request with `requestID`. A queued request leaves the queue and fails with
    /// `RuntimeFailure.cancelled`. For a running request, awaits the backend's `cancel(requestID:)`;
    /// successfully returned output is discarded with `cancelled`. The running operation rethrows
    /// a backend's `RuntimeFailure` unchanged, maps a `ModelEngineRefusal` to `resourceDenied`
    /// and other backend errors to `inferenceFailed`.
    /// An unknown ID does nothing. This requests a stop, not native preemption: a backend may
    /// run its work to the end.
    public func cancel(requestID: UUID) async {
        guard requestSessions[requestID] != nil else { return }
        cancelled.insert(requestID)
        removeQueued(requestID: requestID, error: .cancelled)
        if let package = active[requestID], let backend = loaded[package]?.backend {
            await backend.cancel(requestID: requestID)
        }
    }

    /// Returns the lease named by `reservation` and invalidates its sessions. Requests
    /// recorded against those sessions are cancelled: queued requests fail with
    /// `RuntimeFailure.cancelled`, and running requests receive a backend `cancel(requestID:)`
    /// in an unawaited, unstructured task. The package's idle handling is scheduled, and
    /// the backend is unloaded later, not here: the scheduled wakeup calls `releaseIdle(now:)`
    /// once `idleSeconds` have passed since the package's last use. A reservation that does not
    /// match the current lease does nothing.
    public func release(reservation: RuntimeReservation) {
        guard let lease = leases[reservation.leaseID], lease.value == reservation else { return }
        leases[reservation.leaseID] = nil
        for id in lease.sessions { sessions[id] = nil }
        dropped.subtract(lease.sessions)
        for (requestID, sessionID) in requestSessions where lease.sessions.contains(sessionID) {
            cancelled.insert(requestID)
            removeQueued(requestID: requestID, error: .cancelled)
            if let package = active[requestID], let backend = loaded[package]?.backend {
                Task { await backend.cancel(requestID: requestID) }
            }
        }
        scheduleIdleWakeup(reservation.packageID)
    }

    /// Unloads `packageID` now if it is idle (loaded, no lease, not busy,
    /// neither loading nor unloading), keeping its registration, as an idle release
    /// does without waiting out `idleSeconds`. A caller that knows a backend
    /// will be needed last calls it, so admission does not unload a backend
    /// needed sooner to make room: the fact-extraction batch unloads its judge
    /// once the batch is done, because the next batch needs the judge last.
    /// Returns whether it unloaded.
    @discardableResult
    public func unloadIfIdle(packageID: String) async -> Bool {
        guard let entry = loaded[packageID], !unloading.contains(packageID), loading[packageID] == nil,
              !busy.contains(packageID), !leases.values.contains(where: { $0.value.packageID == packageID }) else { return false }
        cancelIdleWakeup(packageID)
        unloading.insert(packageID)
        await entry.backend.unload()
        loaded[packageID] = nil
        unloading.remove(packageID)
        return true
    }

    /// Unloads each loaded backend that has been idle for at least `idleSeconds` as of `now`.
    /// A backend is skipped while it holds a lease, is busy, or is loading or unloading. Each
    /// unload is awaited in turn, and unloaded packages keep their registrations.
    public func releaseIdle(now: Date) async {
        for (package, entry) in loaded where !unloading.contains(package) && loading[package] == nil
            && !busy.contains(package) && !leases.values.contains(where: { $0.value.packageID == package })
            && now.timeIntervalSince(entry.lastUse) >= idleSeconds {
            cancelIdleWakeup(package)
            unloading.insert(package)
            await entry.backend.unload()
            loaded[package] = nil
            unloading.remove(package)
        }
    }

    public func status(now: Date) async -> RuntimeStatus {
        let snapshot = loaded
        var resident: Int64 = 0; var worker: Int64 = 0
        var hasResident = false; var hasWorker = false
        var unobserved = 0
        for (package, entry) in snapshot {
            guard !busy.contains(package), !unloading.contains(package) else { unobserved += 1; continue }
            let sample = await entry.backend.observedMemory(now: now)
            guard sample.residentBytes != nil || sample.workerBytes != nil else {
                unobserved += 1
                continue
            }
            hasResident = hasResident || sample.residentBytes != nil
            hasWorker = hasWorker || sample.workerBytes != nil
            resident += max(0, sample.residentBytes ?? 0)
            worker += max(0, sample.workerBytes ?? 0)
        }
        let samples = externalAllocations.values.filter { $0.sampledAt != nil }
        let observedResident: Int64? = samples.contains(where: { $0.observedResidentBytes != nil })
            ? samples.reduce(0) { $0 + ($1.observedResidentBytes ?? 0) } : nil
        let observedWorker: Int64? = samples.contains(where: { $0.observedWorkerBytes != nil })
            ? samples.reduce(0) { $0 + ($1.observedWorkerBytes ?? 0) } : nil
        return RuntimeStatus(loadedPackages: snapshot.keys.sorted(), physicalCopies: snapshot.count,
            reservedBytes: accountedBytes(), observedResidentBytes: hasResident ? resident : nil,
            observedWorkerBytes: hasWorker ? worker : nil, unobservedBackends: unobserved,
            queuedRequests: waiters.count, activeRequests: active.count,
            externalEstimatedBytes: externalAllocations.values.reduce(0) { $0 + $1.estimatedPeakBytes },
            externalObservedResidentBytes: observedResident, externalObservedWorkerBytes: observedWorker,
            externalSamplesAt: samples.compactMap(\.sampledAt).max())
    }
}

/// A package's files differed from its descriptor after the backend loaded
/// them; `session` reports it as `RuntimeFailure.assetMismatch`, apart from a
/// load that failed (a `RuntimeFailure` the factory threw comes back as it
/// was; a `ModelEngineRefusal` is `resourceDenied`; any other error is
/// `unavailableBackend`).
private struct PostLoadAssetMismatch: Error {}
