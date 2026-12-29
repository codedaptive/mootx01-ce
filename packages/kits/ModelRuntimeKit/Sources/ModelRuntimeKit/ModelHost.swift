// Kept whole past 150 lines: its members use the actor's private state.
import Foundation
import Synchronization

/// The model host: holds every model a process runs and the load state of
/// each (MODELRUNTIMEKIT_SPEC § The model worker program). It loads models
/// through the loaders it is given, so it is reusable by any product; it holds
/// no pipe or process code (`mootai` adds those). A caller runs a model's
/// requests on the lane of `unit(for:)`; a model is stored before its placement
/// is recorded, so a request arriving in that gap reuses the loaded model.
/// Concurrent first calls of one kind and model share one load (`sharedLoad`).
public actor ModelHost {
    public nonisolated let lanes: ChipLanes
    /// The loaders this host builds models with, and the operations other
    /// kits registered on it.
    public nonisolated let loaders: ModelHostLoaders
    var encoders: [String: any HostedSpanEncoder] = [:]
    var scorers: [String: any HostedPairScorer] = [:]
    private var backends: [String: any ModelRuntimeBackend] = [:]
    private var hosted: [String: HostedValue] = [:]
    var states: [String: ModelLoadStatus] = [:]
    // The loads in flight, each a `Task<T, any Error>` for its kind's `T`, stored
    // type-erased because the four kinds load four types. An entry lives only while
    // its load runs: it holds no result.
    var inFlight: [LoadKey: any Sendable] = [:]
    // The callers that joined each listed load, kept only for `joinCount`.
    private var joins: [LoadKey: Int] = [:]
    // Bumped by `unloadAll(within:)` and `unloadBackend`. A backend load captures it
    // as it is listed.
    private var backendEpoch = 0
    // The epoch each package's backend loads were last discarded at, set by
    // `unloadBackend` for its package and by the unload-all for every backend load
    // in flight. A load whose package carries a mark newer than the epoch it captured
    // is discarded; a load listed after the mark captured an epoch at least as new.
    private var backendDiscards: [String: Int] = [:]
    // Bumped at each backend store; `backendGenerations` holds the value each stored
    // backend got, and loses it when the backend is removed. A classify or generate
    // run captures it with the backend, so a refusal drops only the backend that ran
    // (backends are often structs, with no identity to compare).
    private var backendStores = 0
    private var backendGenerations: [String: Int] = [:]
    var landedDuringLoad: [String: (unit: ModelComputeUnit, held: Bool)] = [:]
    var heldMoveUps: [String: ModelComputeUnit] = [:]
    var waitingOnCompile: Set<String> = []
    nonisolated let compileHooks = Mutex<[(queue: ModelCompileAheadQueue, id: UInt64)]>([])

    /// A host over `loaders`, holding no model yet.
    public init(loaders: ModelHostLoaders, lanes: ChipLanes = ChipLanes()) {
        self.loaders = loaders
        self.lanes = lanes
    }

    deinit {
        for hook in compileHooks.withLock({ $0 }) { hook.queue.removeOnCompiled(hook.id) }
    }

    /// The process rules a model host runs under: an engine refusal ends the
    /// load and nothing loads on the GPU after it (a GPU load right after an
    /// engine refusal aborts the process inside Apple's MPSGraph), and
    /// `gpuFirst` start at the GPU. Call once, before the first load.
    public static func adoptProcessRules(gpuFirst: Set<String>) {
        ModelProcessPolicy.engineRefusalRule = .wait
        ModelProcessPolicy.gpuFirstModels = gpuFirst
    }

    public nonisolated func startingUnit(for model: String, preferring: ModelComputeUnit = .neuralEngine,
                                         startUnit: ModelComputeUnit? = ModelProcessPolicy.startUnit)
        -> ModelComputeUnit {
        ModelProcessPolicy.startingUnit(
            preferring: preferring == .neuralEngine && ModelProcessPolicy.gpuFirstModels.contains(model) ? .gpu : preferring,
            startUnit: startUnit)
    }

    /// The unit `model`'s requests run on: where it loaded, else where its
    /// load starts; nil while it is waiting or off.
    public func unit(for model: String, preferring: ModelComputeUnit = .neuralEngine) -> ModelComputeUnit? {
        guard let status = states[model] else { return startingUnit(for: model, preferring: preferring) }
        switch status.state {
        case .running, .runningLower: return status.unit ?? startingUnit(for: model, preferring: preferring)
        case .waiting, .off: return nil
        }
    }

    /// The load state of every model asked for, by model name.
    public func loadStates() -> [ModelLoadStatus] {
        states.keys.sorted().compactMap { states[$0] }
    }

    /// `texts` through span encoder `model`, loaded on first use. Concurrent
    /// first calls share one load.
    public func encode(model: String, kind: HostedTextKind, texts: [String]) async throws -> [[Float]] {
        let encoder: any HostedSpanEncoder
        if let loaded = encoders[model] {
            encoder = loaded
        } else {
            encoder = try await sharedLoad(.spanEncoder, model) {
                guard let load = loaders.spanEncoders[model] else { throw notHosted(model) }
                try requireAvailable(model)
                return { host in
                    let encoder = try await host.loading(model) { try await load(model, host.startingUnit(for: model)) }
                    host.encoders[model] = encoder
                    host.record(model, placement: await encoder.hostedPlacement())
                    return encoder
                }
            }
        }
        // The run uses the encoder this call holds: a refusal on another caller's
        // run can clear `encoders[model]` while this call is suspended.
        return try await refusingRun(model) { try await encoder.encode(texts, as: kind) }
    }

    /// `passages` scored against `query` by pair scorer `model`, loaded on first use.
    /// Concurrent first calls share one load.
    public func score(model: String, query: String, passages: [String]) async throws -> [Float] {
        let scorer: any HostedPairScorer
        if let loaded = scorers[model] {
            scorer = loaded
        } else {
            scorer = try await sharedLoad(.pairScorer, model) {
                guard let load = loaders.pairScorers[model] else { throw notHosted(model) }
                try requireAvailable(model)
                return { host in
                    let scorer = try await host.loading(model) { try await load(model, host.startingUnit(for: model)) }
                    host.scorers[model] = scorer
                    host.record(model, placement: await scorer.hostedPlacement())
                    return scorer
                }
            }
        }
        // The run uses the scorer this call holds, as in `encode`.
        return try await refusingRun(model) { try await scorer.score(query: query, passages: passages) }
    }

    public func loadBackend(_ descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?) async throws
        -> any ModelRuntimeBackend {
        try descriptor.validateIdentity()
        let packageID = descriptor.packageID
        if let loaded = backends[packageID] { return loaded }
        return try await sharedLoad(.backend, packageID) {
            let load = try backendPrecheck(packageID, descriptor)
            let epoch = backendEpoch
            return { host in
                let produced: (backend: any ModelRuntimeBackend, placement: HostedPlacement?)
                do { produced = try await load(descriptor, judgeTemplateSHA256) } catch {
                    guard !host.isDiscarded(packageID, listedAt: epoch) else { throw ModelHostError.unloaded(packageID) }
                    host.record(packageID, failure: error)
                    throw error
                }
                guard !host.isDiscarded(packageID, listedAt: epoch) else {
                    await produced.backend.unload()
                    throw ModelHostError.unloaded(packageID)
                }
                host.backends[packageID] = produced.backend
                host.backendStores += 1
                host.backendGenerations[packageID] = host.backendStores
                host.record(packageID, placement: produced.placement)
                return produced.backend
            }
        }
    }

    /// The loaded backend of `packageID`, if any.
    public func backend(_ packageID: String) -> (any ModelRuntimeBackend)? { backends[packageID] }

    /// Unload `packageID`'s backend and forget its state, and discard its backend
    /// load in flight, on the terms of `unloadAll(within:)`: the discarded load stores and
    /// records nothing, unloads what it produced, and fails its callers, and every
    /// call that joins it before it ends, with `ModelHostError.unloaded`. Returns
    /// without waiting for that load; the package loads again on a call made after
    /// it ends. Other packages' backends and loads are untouched.
    public func unloadBackend(_ packageID: String) async {
        // The mark, the removal and the forget run with no suspension between them.
        backendEpoch += 1
        backendDiscards[packageID] = backendEpoch
        let backend = backends.removeValue(forKey: packageID)
        backendGenerations[packageID] = nil
        states[packageID] = nil
        waitingOnCompile.remove(packageID)
        forgetMoveUp(packageID)
        await backend?.unload()
    }

    /// A classification by `packageID`'s loaded backend. An engine refusal on
    /// the run drops the package and leaves it waiting, unless the backend that
    /// ran was replaced or unloaded meanwhile (`refusingPackageRun`).
    public func classify(packageID: String, _ request: ClassificationRequest) async throws -> RuntimeClassification {
        guard let backend = backends[packageID] else { throw RuntimeFailure.unsupportedPackage }
        return try await refusingPackageRun(packageID, generation: backendGenerations[packageID]) {
            try await backend.classify(request)
        }
    }

    /// A generation by `packageID`'s loaded backend, on the terms of `classify`.
    func generate(packageID: String, _ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        guard let backend = backends[packageID] else { throw RuntimeFailure.unsupportedPackage }
        return try await refusingPackageRun(packageID, generation: backendGenerations[packageID]) {
            try await backend.generate(request)
        }
    }

    /// A model whose requests the host does not know (the fact chain's Tiny
    /// extractor), built by `make` on first use. Concurrent first calls share
    /// one `make`, and every caller gets the same value. `make` escapes because
    /// it runs in the shared load's task. Its load state is what its owner
    /// reports (`record`).
    ///
    /// One hosted value per model, of the type `M` its first load was requested
    /// as. A request whose `M` is not exactly that type fails with
    /// `ModelHostError.hostedAsAnotherType`, whether the value is stored or comes
    /// from a load in flight that the request joins; its `make` is not called,
    /// nothing is recorded, and the stored value is kept. A joiner of a load that
    /// fails gets that load's error. The match is on the requested type: a value
    /// first requested as a protocol type is served to requests for that protocol
    /// type, not to requests for its concrete type, and a value first requested as
    /// a concrete type is not served as a supertype.
    public func hostedModel<M: Sendable>(_ model: String, make: @escaping @Sendable () async throws -> M)
        async throws -> M {
        let held: HostedValue
        if let stored = hosted[model] {
            held = stored
        } else {
            // The shared load carries the value type-erased, so a joiner of any `M`
            // waits on the one flight and is matched below like a stored value.
            held = try await sharedLoad(.hostedModel, model) {
                () throws -> @Sendable (isolated ModelHost) async throws -> HostedValue in
                try requireAvailable(model)
                return { host in
                    let made = HostedValue(value: try await host.loading(model, make), type: ObjectIdentifier(M.self))
                    host.hosted[model] = made
                    return made
                }
            }
        }
        // The requested types are compared, not the value's dynamic type, so an `M` that is
        // a protocol type matches itself; `as?` alone would also accept a supertype.
        guard held.type == ObjectIdentifier(M.self), let typed = held.value as? M else {
            throw ModelHostError.hostedAsAnotherType(model)
        }
        return typed
    }

    public func record(_ model: String, placement: HostedPlacement?,
                       startUnit: ModelComputeUnit? = ModelProcessPolicy.startUnit) {
        let reason = placement?.fallbackReason
            ?? (ModelProcessPolicy.gpuFirstModels.contains(model) && placement?.unit != .neuralEngine
                ? "started GPU-first (--gpu-first)" : nil)
            ?? ModelProcessPolicy.startUnitReason(placedOn: placement?.unit, startUnit: startUnit)
        settle(ModelLoadStatus(model: model, state: reason == nil ? .running : .runningLower,
                               unit: placement?.unit, reason: reason))
    }

    public func record(_ model: String, failure: any Error) {
        if let waiting = failure as? ModelCompileAhead.Waiting {
            settle(ModelLoadStatus(model: model, state: .waiting, reason: waiting.reason), waitingOnCompile: true)
            return
        }
        guard let refused = failure as? ModelEngineRefusal else {
            let reason = if case ModelHostError.notHosted = failure { "not hosted by this process" }
                else { String(describing: failure) }
            settle(ModelLoadStatus(model: model, state: .off, reason: reason))
            return
        }
        settle(ModelLoadStatus(model: model, state: .waiting,
            reason: "\(refused.reason); \(ModelLoadStatus.gpuFirstHint)\(refused.model)\""))
    }

    /// Unload every backend the host holds and forget its state, and discard every
    /// backend load in flight: a discarded load stores and records nothing, unloads
    /// what it produced, and fails its callers with `ModelHostError.unloaded`.
    /// Waits for those loads to end, for at most `within` from the call; a load
    /// still running then is abandoned, and its package id is returned (sorted
    /// ascending; empty when every discarded load ended in time). An abandoned load
    /// stays discarded, so it stores nothing whenever it ends. A load that starts
    /// after the call is not discarded; a call that joins a discarded load before
    /// it ends gets `unloaded` too. The wait is on the monotonic clock and nothing
    /// it measures is stored. A cancelled calling task stops waiting at once and
    /// reports every discarded load still running as abandoned.
    public func unloadAll(within deadline: Duration) async -> [String] {
        // Taken before any unload, so the stored backends' unloads count against it.
        let until = ContinuousClock.now.advanced(by: deadline)
        // The bump, the marks, the snapshot and the clear of `backends`, `backendGenerations` and `states`
        // run with no suspension between them: every load listed before the bump
        // captured an older epoch than its mark, and every later load captures the
        // new one. The unloads that follow suspend.
        backendEpoch += 1
        let discarded: [(packageID: String, flight: Task<any ModelRuntimeBackend, any Error>)] =
            inFlight.compactMap { key, flight in
                guard key.kind == .backend, let flight = flight as? Task<any ModelRuntimeBackend, any Error> else {
                    return nil
                }
                return (key.model, flight)
            }
        for load in discarded { backendDiscards[load.packageID] = backendEpoch }
        let unloading = backends
        backends = [:]
        backendGenerations = [:]
        for packageID in unloading.keys {
            states[packageID] = nil
            waitingOnCompile.remove(packageID)
            forgetMoveUp(packageID)
        }
        for load in discarded { forgetMoveUp(load.packageID) }
        for backend in unloading.values { await backend.unload() }
        return await Self.awaitEnding(discarded, until: until)
    }

    /// Waits until every load in `loads` ends or `until` passes, whichever is
    /// first, and returns the package ids of the loads still running, sorted. Each
    /// load is watched by its own task that only awaits its ending, so a load that
    /// never ends holds that watcher, never this call.
    private static func awaitEnding(_ loads: [(packageID: String, flight: Task<any ModelRuntimeBackend, any Error>)],
                                    until: ContinuousClock.Instant) async -> [String] {
        guard !loads.isEmpty else { return [] }
        // An element is a package id whose load ended, or nil once the deadline passes.
        let (endings, sink) = AsyncStream.makeStream(of: String?.self)
        for load in loads {
            Task {
                _ = try? await load.flight.value
                sink.yield(load.packageID)
            }
        }
        let timer = Task {
            // Cancelled when every load ends first; the sleep then throws and nothing is yielded.
            guard (try? await Task.sleep(until: until, clock: .continuous)) != nil else { return }
            sink.yield(nil)
        }
        var running = Set(loads.map(\.packageID))
        for await ended in endings {
            guard let ended else { break }
            running.remove(ended)
            if running.isEmpty { break }
        }
        timer.cancel()
        sink.finish()
        return running.sorted()
    }

    /// Whether `packageID`'s backend load listed at `epoch` has been discarded.
    private func isDiscarded(_ packageID: String, listedAt epoch: Int) -> Bool {
        (backendDiscards[packageID] ?? 0) > epoch
    }

    /// The number of callers that have joined the `kind` load of `model` in flight
    /// (0 when none is listed). Tests use this observation point to detect joins,
    /// as the Rust tests do by reading flight reference counts through `state()`
    /// (`rust/src/model_host/tests.rs:346` and `:386`).
    /// Production code does not call this accessor.
    func joinCount(_ kind: LoadKind, _ model: String) -> Int {
        joins[LoadKey(kind: kind, model: model)] ?? 0
    }

    /// The one load of `model` that concurrent first calls of `kind` share. A load
    /// in flight is joined: its value or its error is returned, and `start` is not
    /// called, so a joiner makes no second loader lookup or availability check.
    /// Each join increments the test observation count, cleared when the load ends.
    /// Otherwise `start` makes those checks (throwing their refusal) and returns
    /// the load, which runs in an unstructured task listed in `inFlight`: a
    /// cancelled caller, leader or joiner, does not cancel the load. The listing
    /// follows the empty lookup with no suspension between them, so exactly one
    /// caller leads. The task unlists itself when the load ends, success or failure.
    func sharedLoad<T: Sendable>(_ kind: LoadKind, _ model: String,
        start: () throws -> @Sendable (isolated ModelHost) async throws -> T) async throws -> T {
        let key = LoadKey(kind: kind, model: model)
        // Each kind loads one `T` (a hosted model loads `HostedValue`), so a flight
        // listed under `key` is always a `Task<T, any Error>`; the precondition holds
        // that, rather than leading a second load over the listed one.
        if let listed = inFlight[key] {
            guard let flight = listed as? Task<T, any Error> else {
                preconditionFailure("ModelHost: a \(kind) load of \(model) is in flight as another type")
            }
            joins[key, default: 0] += 1
            return try await flight.value
        }
        let load = try start()
        let flight = Task { try await self.leading(key, load) }
        inFlight[key] = flight
        return try await flight.value
    }

    /// Runs a listed load on the actor and unlists it when it ends.
    private func leading<T: Sendable>(_ key: LoadKey, _ load: @Sendable (isolated ModelHost) async throws -> T)
        async throws -> T {
        defer { inFlight[key] = nil; joins[key] = nil; forgetLandedUnlessLoading(key.model) }
        return try await load(self)
    }

    private func loading<M>(_ model: String, _ load: () async throws -> M) async throws -> M {
        do { return try await load() } catch {
            record(model, failure: error)
            throw error
        }
    }

    /// A run the Neural Engine refused (a shape first used after the load):
    /// the model is dropped and waits, like a load the engine refused.
    private func refusingRun<T>(_ model: String, _ run: () async throws -> T) async throws -> T {
        do { return try await run() } catch let refused as ModelEngineRefusal {
            encoders[model] = nil
            scorers[model] = nil
            record(model, failure: refused)
            throw refused
        }
    }

    /// A classify or generate run the Neural Engine refused, on the backend stored
    /// at `generation`. While that backend is still the package's stored one, it is
    /// removed and the failure recorded, with no suspension between them, so the
    /// package waits like a load the engine refused; the removed backend is then
    /// unloaded. A backend unloaded or replaced while the run was suspended is left
    /// to its unloader: nothing is removed or recorded. The refusal is rethrown
    /// either way. Hosted encoders and scorers are untouched.
    private func refusingPackageRun<T>(_ packageID: String, generation: Int?, _ run: () async throws -> T)
        async throws -> T {
        do { return try await run() } catch let refused as ModelEngineRefusal {
            guard backendGenerations[packageID] == generation else { throw refused }
            let backend = backends.removeValue(forKey: packageID)
            backendGenerations[packageID] = nil
            record(packageID, failure: refused)
            await backend?.unload()
            throw refused
        }
    }

    func requireAvailable(_ model: String) throws {
        if let status = states[model], status.state == .waiting || status.state == .off {
            throw ModelHostError.unavailable(model: model, state: status.state, reason: status.reason)
        }
    }

    func notHosted(_ model: String) -> ModelHostError {
        record(model, failure: ModelHostError.notHosted(model))
        return .notHosted(model)
    }
}

/// A hosted model's value and the type `M` its first load was requested as,
/// which `ModelHost.hostedModel` matches each request's `M` against.
private struct HostedValue: Sendable {
    let value: any Sendable
    let type: ObjectIdentifier
}

/// One load in flight: its kind and its model or package id.
struct LoadKey: Hashable, Sendable {
    let kind: LoadKind
    let model: String
}
