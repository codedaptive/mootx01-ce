import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit

/// A span encoder whose placement and answers are fixed.
private struct FixedEncoder: HostedSpanEncoder {
    let placement: HostedPlacement?
    func encode(_ texts: [String], as kind: HostedTextKind) async throws -> [[Float]] {
        if texts.contains("refused shape") { throw ModelEngineRefusal(model: "on", reason: "refused on run") }
        return texts.map { [Float($0.count), kind == .query ? 1 : 0] }
    }
    func hostedPlacement() async -> HostedPlacement? { placement }
}

private struct Broken: Error, CustomStringConvertible {
    var description: String { "no r<rows>_l<length> entrypoint" }
}

/// A hosted model's instance: a class, so the single-load tests compare identity with `===`.
private final class HostedInstance: Sendable {}

/// The value a `hostedModel("tiny")` request makes, and the other type a later request for
/// the same name asks for. Both are classes, so identity (`===`) tells the stored value apart.
private final class TinyModel: Sendable {}
private final class OtherModel: Sendable {}

/// A protocol a hosted request can name as its type, and a class conforming to it.
private protocol HostedProtocol: Sendable {}
private final class ProtocolModel: HostedProtocol {}

/// Polls for the state for up to 10 seconds, recording an issue on timeout so a
/// missing state fails the test instead of hanging it. Cancellation returns false.
private func awaitUntil(_ what: String, _ ready: @Sendable () async -> Bool) async -> Bool {
    let until = ContinuousClock.now.advanced(by: .seconds(10))
    while ContinuousClock.now < until {
        guard !Task.isCancelled else { return false }
        if await ready() { return true }
        await Task.yield()
    }
    guard !Task.isCancelled else { return false }
    Issue.record("\(what) was never reached")
    return false
}

/// A backend that answers no request: the single-load tests need an instance to hold.
private struct IdleBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        throw RuntimeFailure.unsupportedPackage
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.unsupportedPackage
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}

/// The single-load latch. Its first loader waits for an observed join or a second
/// loader; the observation also releases it on timeout or cancellation. A second
/// loader opens the latch at once so the count assertion fails fast.
private final class LoadLatch: Sendable {
    private let calls = Mutex(0)
    private let joined = Mutex<(@Sendable () async -> Bool)?>(nil)
    private let arrivals: AsyncStream<Void>
    private let arrive: AsyncStream<Void>.Continuation

    init() {
        let (stream, continuation) = AsyncStream.makeStream(of: Void.self)
        arrivals = stream
        arrive = continuation
    }

    /// The number of loader invocations so far.
    var count: Int { calls.withLock { $0 } }

    /// Sets the join observation before any caller starts, so an observed join
    /// releases the first loader without waiting for the timeout.
    func observe(_ joined: @Sendable @escaping () async -> Bool) {
        self.joined.withLock { $0 = joined }
    }

    /// One loader invocation, numbered from 1. The first waits for an observed
    /// join, a second arrival, or observation timeout or cancellation; the second
    /// opens the latch and returns at once.
    @discardableResult
    func enter() async -> Int {
        let invocation = calls.withLock { value -> Int in
            value += 1
            return value
        }
        switch invocation {
        case 1: await untilSecondArrival()
        case 2:
            arrive.yield()
            arrive.finish()
        default: break
        }
        return invocation
    }

    /// Races join observation (including timeout or cancellation) against a second
    /// loader's fail-fast arrival; the losing side is cancelled. Without an observer,
    /// records an issue and returns.
    private func untilSecondArrival() async {
        guard let observer = joined.withLock({ $0 }) else {
            Issue.record("the load latch has no join observer")
            return
        }
        await withTaskGroup(of: Void.self) { group in
            group.addTask { for await _ in self.arrivals { break } }
            group.addTask {
                _ = await awaitUntil("a joined caller") { await observer() }
            }
            _ = await group.next()
            group.cancelAll()
        }
    }
}

/// A thread-safe counter the unload test reads after its tasks end.
private final class Counter: Sendable {
    private let value = Mutex(0)

    /// The count so far.
    var current: Int { value.withLock { $0 } }

    /// Count one more and return the new count (1 for the first).
    @discardableResult
    func next() -> Int {
        value.withLock { count -> Int in
            count += 1
            return count
        }
    }
}

/// A backend that runs `onUnload` on each unload; the unload test counts or signals with it.
private struct SignallingBackend: ModelRuntimeBackend {
    let onUnload: @Sendable () -> Void
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        throw RuntimeFailure.unsupportedPackage
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.unsupportedPackage
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async { onUnload() }
}

/// Whether `error` is a load's own failure, or the `unavailable` a caller sees once
/// that failure is recorded as `off` (`ModelHost.requireAvailable`).
private func isLoadFailureOrUnavailable(_ error: (any Error)?) -> Bool {
    guard let error else { return false }
    if error is Broken { return true }
    if let hostError = error as? ModelHostError, case .unavailable(_, .off, _) = hostError { return true }
    return false
}

/// The model host (MODELRUNTIMEKIT_SPEC § The model worker program): its
/// lanes, and the load state each kind of load leaves.
@Suite("Model host")
struct ModelHostTests {
    @Test("each load ends in one state: running, lower, waiting with its restart, or off")
    func loadStates() async throws {
        let spanEncoders: [String: ModelHostLoaders.SpanEncoderLoader] = [
            "on": { _, unit in FixedEncoder(placement: HostedPlacement(unit: unit)) },
            "lower": { _, _ in FixedEncoder(placement: HostedPlacement(unit: .cpu, fallbackReason: "neural-engine: no")) },
            "refused": { model, _ in throw ModelEngineRefusal(model: model, reason: "no ANE resources") },
            "broken": { _, _ in throw Broken() },
        ]
        let host = ModelHost(loaders: ModelHostLoaders(spanEncoders: spanEncoders))
        let encoded: [[Float]] = try await host.encode(model: "on", kind: .query, texts: ["abc"])
        #expect(encoded == [[3, 1]])
        _ = try await host.encode(model: "lower", kind: .span, texts: ["a"])
        await #expect(throws: ModelEngineRefusal.self) { _ = try await host.encode(model: "refused", kind: .span, texts: ["a"]) }
        await #expect(throws: Broken.self) { _ = try await host.encode(model: "broken", kind: .span, texts: ["a"]) }
        await #expect(throws: ModelHostError.notHosted("absent")) { _ = try await host.encode(model: "absent", kind: .span, texts: []) }
        // A waiting model is not loaded again in this process.
        await #expect(throws: ModelHostError.self) { _ = try await host.encode(model: "refused", kind: .span, texts: ["a"]) }
        let loaded: [ModelLoadStatus] = await host.loadStates()
        let states: [String: ModelLoadStatus] = Dictionary(uniqueKeysWithValues: loaded.map {
            (status: ModelLoadStatus) -> (String, ModelLoadStatus) in (status.model, status) })
        let onStatus: ModelLoadStatus? = states["on"]
        let lowerStatus: ModelLoadStatus? = states["lower"]
        let refusedStatus: ModelLoadStatus? = states["refused"]
        let brokenStatus: ModelLoadStatus? = states["broken"]
        let absentStatus: ModelLoadStatus? = states["absent"]
        let expectedOn: ModelLoadStatus = ModelLoadStatus(model: "on", state: .running, unit: .neuralEngine)
        #expect(onStatus == expectedOn)
        let expectedLower: ModelLoadStatus = ModelLoadStatus(model: "lower", state: .runningLower, unit: .cpu,
                                                             reason: "neural-engine: no")
        #expect(lowerStatus == expectedLower)
        #expect(refusedStatus?.state == .waiting && refusedStatus?.unit == nil)
        #expect(refusedStatus?.reason == "no ANE resources; restart mootai with --gpu-first \"refused\"")
        #expect(refusedStatus?.gpuFirstValue == "refused")
        #expect(brokenStatus?.state == .off && brokenStatus?.reason == "no r<rows>_l<length> entrypoint")
        let expectedAbsent: ModelLoadStatus = ModelLoadStatus(model: "absent", state: .off, reason: "not hosted by this process")
        #expect(absentStatus == expectedAbsent)
        let noRungReason: String = "neural-engine: compiled entry missing; not compiled at use; gpu: no gpu provider"
        await host.record("no-rung", failure: ModelComputeLadder.NoRung(reason: noRungReason))
        let noRungStatus: ModelLoadStatus? = await host.loadStates().first { (status: ModelLoadStatus) -> Bool in
            status.model == "no-rung" }
        #expect(noRungStatus == ModelLoadStatus(model: "no-rung", state: .off, reason: noRungReason))
        let waitingData: Data = try JSONEncoder().encode(try #require(refusedStatus))
        let waiting: [String: Any]? = try JSONSerialization.jsonObject(with: waitingData) as? [String: Any]
        let lowerData: Data = try JSONEncoder().encode(try #require(lowerStatus))
        let lower: [String: Any]? = try JSONSerialization.jsonObject(with: lowerData) as? [String: Any]
        let waitingState: String? = waiting?["state"] as? String
        #expect(waitingState == "waiting")
        let lowerState: String? = lower?["state"] as? String
        #expect(lowerState == "runningLower")
        let slotsData: Data = try JSONEncoder().encode(ChipSlotCount(neuralEngine: 2, gpu: 2, cpu: 2))
        let slots: [String: Int]? = try JSONSerialization.jsonObject(with: slotsData) as? [String: Int]
        #expect(slots == ["neuralEngine": 2, "gpu": 2, "cpu": 2])
        let onUnit: ModelComputeUnit? = await host.unit(for: "on")
        #expect(onUnit == .neuralEngine)
        let lowerUnit: ModelComputeUnit? = await host.unit(for: "lower")
        #expect(lowerUnit == .cpu)
        let refusedUnit: ModelComputeUnit? = await host.unit(for: "refused")
        #expect(refusedUnit == nil)
        let brokenUnit: ModelComputeUnit? = await host.unit(for: "broken")
        #expect(brokenUnit == nil)
        // A refusal on a run (a shape first used after the load) drops the model, which then waits.
        await #expect(throws: ModelEngineRefusal.self) { _ = try await host.encode(model: "on", kind: .span, texts: ["refused shape"]) }
        let droppedUnit: ModelComputeUnit? = await host.unit(for: "on")
        #expect(droppedUnit == nil)
        let dropped: ModelLoadStatus? = await host.loadStates().first { (status: ModelLoadStatus) -> Bool in status.model == "on" }
        #expect(dropped?.state == .waiting)
    }

    @Test("a waiting model's reason gives its --gpu-first value; any other state or a malformed reason gives none")
    func gpuFirstValue() async {
        let host = ModelHost(loaders: ModelHostLoaders())
        // A model id carrying a quote round-trips: the value ends at the reason's last quote.
        await host.record("q\"m", failure: ModelEngineRefusal(model: "q\"m", reason: "no ANE resources"))
        let quoted: ModelLoadStatus? = await host.loadStates().first { (status: ModelLoadStatus) -> Bool in status.model == "q\"m" }
        #expect(quoted?.reason == "no ANE resources; restart mootai with --gpu-first \"q\"m\"")
        #expect(quoted?.gpuFirstValue == "q\"m")
        // A refusal reason that itself carries the hint: the value is read after the hint's last occurrence.
        await host.record("b", failure: ModelEngineRefusal(model: "b", reason: "x; restart mootai with --gpu-first \"a\""))
        let hinted: ModelLoadStatus? = await host.loadStates().first { (status: ModelLoadStatus) -> Bool in status.model == "b" }
        #expect(hinted?.reason == "x; restart mootai with --gpu-first \"a\"; restart mootai with --gpu-first \"b\"")
        #expect(hinted?.gpuFirstValue == "b")
        // A model id opening with a combining mark: the search is by Unicode scalar, so the mark does not merge
        // with the hint's closing quote and the value matches Rust's byte search.
        await host.record("\u{301}m", failure: ModelEngineRefusal(model: "\u{301}m", reason: "no ANE resources"))
        let combining: ModelLoadStatus? = await host.loadStates().first { (status: ModelLoadStatus) -> Bool in
            status.model.unicodeScalars.elementsEqual("\u{301}m".unicodeScalars) }
        let combiningReason: String? = combining?.reason
        let combiningValue: String? = combining?.gpuFirstValue
        #expect(combiningReason?.unicodeScalars.elementsEqual(
            "no ANE resources; restart mootai with --gpu-first \"\u{301}m\"".unicodeScalars) == true)
        #expect(combiningValue?.unicodeScalars.elementsEqual("\u{301}m".unicodeScalars) == true)
        let reason: String = "no ANE resources; restart mootai with --gpu-first \"m\""
        let waitingValue: String? = ModelLoadStatus(model: "m", state: .waiting, reason: reason).gpuFirstValue
        #expect(waitingValue == "m")
        let otherStates: [ModelLoadState] = [ModelLoadState.off, .running, .runningLower]
        for state in otherStates {
            let otherValue: String? = ModelLoadStatus(model: "m", state: state, reason: reason).gpuFirstValue
            #expect(otherValue == nil)
        }
        let noHintValue: String? = ModelLoadStatus(model: "m", state: .waiting, reason: "no ANE resources").gpuFirstValue
        #expect(noHintValue == nil)
        let noReasonValue: String? = ModelLoadStatus(model: "m", state: .waiting).gpuFirstValue
        #expect(noReasonValue == nil)
        let emptyValue: String? = ModelLoadStatus(model: "m", state: .waiting,
                                                  reason: "no ANE resources; restart mootai with --gpu-first \"\"").gpuFirstValue
        #expect(emptyValue == nil)
        // No closing quote: no value.
        let unclosedValue: String? = ModelLoadStatus(model: "m", state: .waiting,
                                                     reason: "no ANE resources; restart mootai with --gpu-first \"m").gpuFirstValue
        #expect(unclosedValue == nil)
        // Text after the closing quote is ignored: the value ends at the reason's last quote.
        let trailingValue: String? = ModelLoadStatus(model: "m", state: .waiting,
                                                     reason: "no ANE resources; restart mootai with --gpu-first \"m\" extra").gpuFirstValue
        #expect(trailingValue == "m")
    }

    @Test("a GPU-first model starts at the GPU and runs lower; the process default is the ladder")
    func gpuFirst() async throws {
        #expect(ModelProcessPolicy.engineRefusalRule == .fallBack && ModelProcessPolicy.gpuFirstModels.isEmpty)
        let started = Mutex<ModelComputeUnit?>(nil)
        let host = ModelHost(loaders: ModelHostLoaders(spanEncoders: [
            "gpu-first-only": { _, unit in started.withLock { $0 = unit }; return FixedEncoder(placement: HostedPlacement(unit: unit)) },
        ]))
        ModelProcessPolicy.gpuFirstModels = ["gpu-first-only"]
        defer { ModelProcessPolicy.gpuFirstModels = [] }
        _ = try await host.encode(model: "gpu-first-only", kind: .span, texts: ["a"])
        #expect(started.withLock { $0 } == .gpu)
        #expect(await host.loadStates() == [ModelLoadStatus(model: "gpu-first-only", state: .runningLower, unit: .gpu,
                                                           reason: "started GPU-first (--gpu-first)")])
        await host.recheckAfterCompile(model: "gpu-first-only", unit: .neuralEngine,
            compiles: [ModelUnitCompile(model: "gpu-first-only", unit: .neuralEngine, outcome: .compiled)],
            queueHoldsMore: false)
        #expect(await host.loadStates() == [ModelLoadStatus(model: "gpu-first-only", state: .runningLower, unit: .gpu,
                                                           reason: "started GPU-first (--gpu-first)")])
        #expect(ModelProcessPolicy.isEngineRefusal(ModelEngineRefusal(model: "m", reason: "r")))
        #expect(!ModelProcessPolicy.isEngineRefusal(Broken()))
        struct Contended: Error, CustomStringConvertible {
            var description: String { #"loadFailed("entrypoint 'r1_l32': KernelError(kernelName: "main")")"# }
        }
        #expect(ModelProcessPolicy.isEngineRefusal(Contended()))
    }

    @Test("a start unit floors where a model starts, and a model started there runs lower")
    func startUnit() async {
        let host = ModelHost(loaders: ModelHostLoaders())
        #expect(host.startingUnit(for: "start-unit-only", startUnit: .gpu) == .gpu)
        #expect(host.startingUnit(for: "start-unit-only", preferring: .cpu, startUnit: .gpu) == .cpu)
        await host.record("start-unit-only", placement: HostedPlacement(unit: .gpu), startUnit: .gpu)
        #expect(await host.loadStates() == [ModelLoadStatus(model: "start-unit-only", state: .runningLower, unit: .gpu,
                                                           reason: "started on the gpu (--start-unit)")])
    }

    // Eight callers race the first call of one hosted model. One load builds the
    // instance, and every caller receives that same instance.
    @Test("concurrent first calls of a hosted model share one load")
    func concurrentFirstCallsShareOneHostedLoad() async throws {
        let latch = LoadLatch()
        let host = ModelHost(loaders: ModelHostLoaders())
        latch.observe { await host.joinCount(.hostedModel, "tiny") >= 1 }
        let results = try await withThrowingTaskGroup(of: HostedInstance.self) { group in
            for _ in 0..<8 {
                group.addTask {
                    try await host.hostedModel("tiny") { () async throws -> HostedInstance in
                        await latch.enter()
                        return HostedInstance()
                    }
                }
            }
            var collected: [HostedInstance] = []
            for try await instance in group { collected.append(instance) }
            return collected
        }
        #expect(latch.count == 1)
        #expect(results.count == 8)
        let first = results.first
        #expect(results.allSatisfy { $0 === first })
    }

    // A stored hosted value refuses a request for another type. The refusal makes
    // nothing and records nothing, and a request for the stored type still gets the stored value.
    @Test("a request for another type than the stored hosted value fails, records nothing, and keeps the stored value")
    func hostedStoredValueRefusesAnotherType() async throws {
        let host = ModelHost(loaders: ModelHostLoaders())
        let first = try await host.hostedModel("tiny") { TinyModel() }
        let otherMakes = Counter()
        await #expect(throws: ModelHostError.hostedAsAnotherType("tiny")) {
            _ = try await host.hostedModel("tiny") { () async throws -> OtherModel in
                otherMakes.next()
                return OtherModel()
            }
        }
        #expect(otherMakes.current == 0)
        #expect(await host.loadStates().first { $0.model == "tiny" } == nil)
        let again = try await host.hostedModel("tiny") { TinyModel() }
        #expect(again === first)
    }

    // The match is on the stored value's exact type. `any Sendable` is a supertype of
    // the stored class, so a request as that supertype fails as well, and its make never runs.
    @Test("a request as a supertype of the stored hosted value fails: the match is on the exact type")
    func hostedStoredValueMatchesExactType() async throws {
        let host = ModelHost(loaders: ModelHostLoaders())
        _ = try await host.hostedModel("tiny") { TinyModel() }
        let makes = Counter()
        await #expect(throws: ModelHostError.hostedAsAnotherType("tiny")) {
            _ = try await host.hostedModel("tiny") { () async throws -> any Sendable in
                makes.next()
                return TinyModel()
            }
        }
        #expect(makes.current == 0)
    }

    // The match is on the type the value was first requested as, not on the value's dynamic
    // type. A value first requested as a protocol type is served again to that protocol type
    // with one make, and refused to its concrete type.
    @Test("a hosted value first requested as a protocol type is served to that type and refused to its concrete type")
    func hostedMatchesTheRequestedProtocolType() async throws {
        let host = ModelHost(loaders: ModelHostLoaders())
        let makes = Counter()
        let first = try await host.hostedModel("tiny") { () async throws -> any HostedProtocol in
            makes.next()
            return ProtocolModel()
        }
        let again = try await host.hostedModel("tiny") { () async throws -> any HostedProtocol in
            makes.next()
            return ProtocolModel()
        }
        #expect(makes.current == 1)
        let firstInstance = try #require(first as? ProtocolModel)
        let againInstance = try #require(again as? ProtocolModel)
        #expect(firstInstance === againInstance)
        await #expect(throws: ModelHostError.hostedAsAnotherType("tiny")) {
            _ = try await host.hostedModel("tiny") { () async throws -> ProtocolModel in
                makes.next()
                return ProtocolModel()
            }
        }
        #expect(makes.current == 1)
    }

    // A request for another type that joins a load in flight fails with `hostedAsAnotherType`.
    // The leader keeps its value, the other make never runs, and nothing is recorded under the name.
    // `entered` shows the leader's load is in flight; observing the join before opening the gate
    // pins the in-flight path rather than the stored-value path, which gives the same error.
    @Test("a request for another type that joins a load in flight fails with hostedAsAnotherType, and the leader keeps its value")
    func hostedJoinerOfAnotherTypeFailsWhileLoadInFlight() async throws {
        let entered = AsyncStream.makeStream(of: Void.self)
        let gate = AsyncStream.makeStream(of: Void.self)
        let otherMakes = Counter()
        let host = ModelHost(loaders: ModelHostLoaders())
        let leader = Task { () async throws -> TinyModel in
            try await host.hostedModel("tiny") { () async throws -> TinyModel in
                entered.continuation.yield()
                for await _ in gate.stream { break }
                return TinyModel()
            }
        }
        for await _ in entered.stream { break }
        let joiner = Task { () -> (any Error)? in
            do {
                _ = try await host.hostedModel("tiny") { () async throws -> OtherModel in
                    otherMakes.next()
                    return OtherModel()
                }
                return nil
            } catch {
                return error
            }
        }
        _ = await awaitUntil("the joiner's join") { await host.joinCount(.hostedModel, "tiny") == 1 }
        gate.continuation.yield()
        let instance = try await leader.value
        #expect(await joiner.value as? ModelHostError == .hostedAsAnotherType("tiny"))
        #expect(otherMakes.current == 0)
        #expect(await host.loadStates().first { $0.model == "tiny" } == nil)
        let later = try await host.hostedModel("tiny") { TinyModel() }
        #expect(later === instance)
    }

    // The load of one type fails. A joiner of another type gets that load's own error,
    // not `hostedAsAnotherType`, and the other make never runs. Observing the join before
    // opening the gate pins the in-flight path: a late arrival gets `unavailable` instead.
    @Test("a joiner of another type gets the in-flight load's own error, not hostedAsAnotherType")
    func hostedJoinerOfAnotherTypeGetsFlightFailure() async throws {
        let entered = AsyncStream.makeStream(of: Void.self)
        let gate = AsyncStream.makeStream(of: Void.self)
        let otherMakes = Counter()
        let host = ModelHost(loaders: ModelHostLoaders())
        let leader = Task { () -> (any Error)? in
            do {
                _ = try await host.hostedModel("tiny") { () async throws -> TinyModel in
                    entered.continuation.yield()
                    for await _ in gate.stream { break }
                    throw Broken()
                }
                return nil
            } catch {
                return error
            }
        }
        for await _ in entered.stream { break }
        let joiner = Task { () -> (any Error)? in
            do {
                _ = try await host.hostedModel("tiny") { () async throws -> OtherModel in
                    otherMakes.next()
                    return OtherModel()
                }
                return nil
            } catch {
                return error
            }
        }
        _ = await awaitUntil("the joiner's join") { await host.joinCount(.hostedModel, "tiny") == 1 }
        gate.continuation.yield()
        let leaderError = await leader.value
        let joinerError = await joiner.value
        #expect(leaderError is Broken)
        #expect(joinerError is Broken)
        #expect(otherMakes.current == 0)
    }

    // Eight callers race the first encode through one span encoder. One loader run
    // serves all of them, and each call returns the same answer.
    @Test("concurrent first calls of a span encoder share one load")
    func concurrentFirstCallsShareOneEncoderLoad() async throws {
        let latch = LoadLatch()
        let host = ModelHost(loaders: ModelHostLoaders(spanEncoders: [
            "shared": { _, unit in
                await latch.enter()
                return FixedEncoder(placement: HostedPlacement(unit: unit))
            },
        ]))
        latch.observe { await host.joinCount(.spanEncoder, "shared") >= 1 }
        let outputs = try await withThrowingTaskGroup(of: [[Float]].self) { group in
            for _ in 0..<8 {
                group.addTask { try await host.encode(model: "shared", kind: .span, texts: ["abc"]) }
            }
            var collected: [[[Float]]] = []
            for try await output in group { collected.append(output) }
            return collected
        }
        #expect(latch.count == 1)
        #expect(outputs.count == 8)
        #expect(outputs.allSatisfy { $0 == [[3, 0]] })
        #expect(await host.loadStates().first { $0.model == "shared" }?.state == .running)
    }

    @Test("a failed load reaches every joined caller, and an unloaded backend loads again")
    func failedBackendLoadIsSharedAndReloadsAfterUnload() async throws {
        let descriptor = try validDescriptor()
        let packageID = descriptor.packageID
        let latch = LoadLatch()
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            let invocation = await latch.enter()
            if invocation == 1 { throw Broken() }
            return (backend: IdleBackend(), placement: nil)
        }))
        latch.observe { await host.joinCount(.backend, packageID) >= 1 }
        let outcomes = try await withThrowingTaskGroup(of: (any Error)?.self) { group in
            for _ in 0..<8 {
                group.addTask {
                    do {
                        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
                        return nil
                    } catch {
                        return error
                    }
                }
            }
            var collected: [(any Error)?] = []
            for try await outcome in group { collected.append(outcome) }
            return collected
        }
        #expect(latch.count == 1)
        #expect(outcomes.count == 8)
        #expect(outcomes.allSatisfy(isLoadFailureOrUnavailable))
        #expect(await host.loadStates().first { $0.model == packageID }?.state == .off)
        await host.unloadBackend(packageID)
        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
        #expect(latch.count == 2)
        #expect(await host.loadStates().first { $0.model == packageID }?.state == .running)
    }

    @Test("unloadAll discards a backend load in flight: its caller gets unloaded, nothing stays loaded, and it loads again")
    func unloadAllDiscardsABackendLoadInFlight() async throws {
        let held = try validDescriptor("held")
        let other = try validDescriptor("other")
        let entered = AsyncStream.makeStream(of: Void.self)
        let gate = AsyncStream.makeStream(of: Void.self)
        let otherUnloaded = AsyncStream.makeStream(of: Void.self)
        let loads = Counter()
        let heldUnloads = Counter()
        let otherUnloads = Counter()
        let host = ModelHost(loaders: ModelHostLoaders(backends: { descriptor, _ in
            if descriptor.packageID == other.packageID {
                return (backend: SignallingBackend { otherUnloads.next(); otherUnloaded.continuation.yield() },
                        placement: nil)
            }
            if loads.next() == 1 {
                entered.continuation.yield()
                for await _ in gate.stream { break }
            }
            return (backend: SignallingBackend { heldUnloads.next() }, placement: nil)
        }))
        _ = try await host.loadBackend(other, judgeTemplateSHA256: nil)
        let leader = Task { () -> (any Error)? in
            do {
                _ = try await host.loadBackend(held, judgeTemplateSHA256: nil)
                return nil
            } catch {
                return error
            }
        }
        for await _ in entered.stream { break }
        let unloading = Task { await host.unloadAll(within: .seconds(60)) }
        for await _ in otherUnloaded.stream { break }
        gate.continuation.yield()
        #expect(await unloading.value == [])
        #expect(heldUnloads.current == 1)
        let outcome = await leader.value
        #expect(outcome as? ModelHostError == .unloaded(held.packageID))
        #expect(await host.backend(held.packageID) == nil)
        #expect(await host.backend(other.packageID) == nil)
        #expect(heldUnloads.current == 1)
        #expect(otherUnloads.current == 1)
        #expect(await host.loadStates().isEmpty)
        _ = try await host.loadBackend(held, judgeTemplateSHA256: nil)
        #expect(loads.current == 2)
        #expect(await host.loadStates().first { $0.model == held.packageID }?.state == .running)
    }

    @Test("unloadBackend discards that package's load in flight and leaves another package's load alone")
    func unloadBackendDiscardsThatPackagesLoadInFlight() async throws {
        let held = try validDescriptor("held")
        let kept = try validDescriptor("kept")
        let heldEntered = AsyncStream.makeStream(of: Void.self)
        let keptEntered = AsyncStream.makeStream(of: Void.self)
        let heldGate = AsyncStream.makeStream(of: Void.self)
        let keptGate = AsyncStream.makeStream(of: Void.self)
        let heldLoads = Counter()
        let heldUnloads = Counter()
        let keptUnloads = Counter()
        let host = ModelHost(loaders: ModelHostLoaders(backends: { descriptor, _ in
            if descriptor.packageID == kept.packageID {
                keptEntered.continuation.yield()
                for await _ in keptGate.stream { break }
                return (backend: SignallingBackend { keptUnloads.next() }, placement: nil)
            }
            if heldLoads.next() == 1 {
                heldEntered.continuation.yield()
                for await _ in heldGate.stream { break }
            }
            return (backend: SignallingBackend { heldUnloads.next() }, placement: nil)
        }))
        let heldLoad = Task { await loadOutcome(host, held) }
        for await _ in heldEntered.stream { break }
        let keptLoad = Task { await loadOutcome(host, kept) }
        for await _ in keptEntered.stream { break }
        await host.unloadBackend(held.packageID)
        heldGate.continuation.yield()
        #expect(await heldLoad.value as? ModelHostError == .unloaded(held.packageID))
        #expect(heldUnloads.current == 1)
        #expect(await host.backend(held.packageID) == nil)
        #expect(await host.loadStates().allSatisfy { $0.model != held.packageID })
        keptGate.continuation.yield()
        #expect(await keptLoad.value == nil)
        #expect(await host.backend(kept.packageID) != nil)
        #expect(keptUnloads.current == 0)
        #expect(await host.loadStates().first { $0.model == kept.packageID }?.state == .running)
        _ = try await host.loadBackend(held, judgeTemplateSHA256: nil)
        #expect(heldLoads.current == 2)
        #expect(await host.loadStates().first { $0.model == held.packageID }?.state == .running)
    }

    @Test("unloadBackend unloads a stored backend and forgets it, leaving another package loaded")
    func unloadBackendUnloadsAStoredBackend() async throws {
        let stored = try validDescriptor("stored")
        let other = try validDescriptor("other")
        let unloads = Counter()
        let host = ModelHost(loaders: ModelHostLoaders(backends: { descriptor, _ in
            if descriptor.packageID == stored.packageID {
                return (backend: SignallingBackend { unloads.next() }, placement: nil)
            }
            return (backend: IdleBackend(), placement: nil)
        }))
        _ = try await host.loadBackend(stored, judgeTemplateSHA256: nil)
        _ = try await host.loadBackend(other, judgeTemplateSHA256: nil)
        await host.unloadBackend(stored.packageID)
        #expect(unloads.current == 1)
        #expect(await host.backend(stored.packageID) == nil)
        #expect(await host.backend(other.packageID) != nil)
        #expect(await host.loadStates().map(\.model) == [other.packageID])
    }

    @Test("unloadAll returns by its deadline over a hung load, reports it abandoned, and the load stores nothing later")
    func unloadAllAbandonsALoadStillRunningAtItsDeadline() async throws {
        let hung = try validDescriptor("hung")
        let entered = AsyncStream.makeStream(of: Void.self)
        let gate = AsyncStream.makeStream(of: Void.self)
        let loads = Counter()
        let unloads = Counter()
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            if loads.next() == 1 {
                entered.continuation.yield()
                for await _ in gate.stream { break }
            }
            return (backend: SignallingBackend { unloads.next() }, placement: nil)
        }))
        let hungLoad = Task { await loadOutcome(host, hung) }
        for await _ in entered.stream { break }
        let abandoned = await host.unloadAll(within: .milliseconds(50))
        #expect(abandoned == [hung.packageID])
        #expect(unloads.current == 0)
        #expect(await host.backend(hung.packageID) == nil)
        gate.continuation.yield()
        #expect(await hungLoad.value as? ModelHostError == .unloaded(hung.packageID))
        #expect(unloads.current == 1)
        #expect(await host.backend(hung.packageID) == nil)
        #expect(await host.loadStates().isEmpty)
        _ = try await host.loadBackend(hung, judgeTemplateSHA256: nil)
        #expect(loads.current == 2)
        #expect(await host.loadStates().first { $0.model == hung.packageID }?.state == .running)
    }
}

private func loadOutcome(_ host: ModelHost, _ descriptor: ModelPackageDescriptor) async -> (any Error)? {
    do {
        _ = try await host.loadBackend(descriptor, judgeTemplateSHA256: nil)
        return nil
    } catch {
        return error
    }
}
