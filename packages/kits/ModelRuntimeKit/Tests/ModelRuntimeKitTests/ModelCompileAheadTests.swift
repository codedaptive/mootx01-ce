import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

struct CompileRow: Sendable, CustomTestStringConvertible {
    enum Failure: Sendable { case broken, refused }
    var name: String
    var units: [ModelComputeUnit] = [.neuralEngine]
    var entries: [ModelComputeUnit: ModelCompiledEntry]
    var failures: [ModelComputeUnit: [Failure]] = [:]
    var ladders: [ModelComputeUnit: ModelComputeUnit] = [:]
    var clears = false
    var alarms = false
    var hosted = true
    var outcomes: [ModelUnitCompile.Outcome]
    var events: [String]
    var testDescription: String { name }
}

private let compileRows: [CompileRow] = [
    .init(name: "a missing entry is compiled, announced before its load", entries: [.neuralEngine: .missing],
          outcomes: [.compiled], events: ["announce m neural-engine", "load neural-engine"]),
    .init(name: "an entry in place loads once and is not compiled again", entries: [.neuralEngine: .inPlace],
          outcomes: [.alreadyCompiled], events: ["load neural-engine"]),
    .init(name: "in place, the load fails and the provider clears: compiled", entries: [.neuralEngine: .inPlace],
          failures: [.neuralEngine: [.broken]], clears: true, outcomes: [.compiled],
          events: ["load neural-engine", "announce m neural-engine", "load neural-engine"]),
    .init(name: "in place, the load fails and the entry stays: failed", entries: [.neuralEngine: .inPlace],
          failures: [.neuralEngine: [.broken]], outcomes: [.failed("neural-engine load failed")],
          events: ["load neural-engine"]),
    .init(name: "in place, a guard refusal: failed with no second load", entries: [.neuralEngine: .inPlace],
          failures: [.neuralEngine: [.refused]], clears: true,
          outcomes: [.failed("m: the Neural Engine refused it: MPSGraph refused the graph")], events: ["load neural-engine"]),
    .init(name: "a unit with no entry has nothing to compile", units: [.cpu], entries: [:],
          outcomes: [.nothingToCompile], events: []),
    .init(name: "a thrown error fails the unit", entries: [.neuralEngine: .missing], failures: [.neuralEngine: [.broken]],
          outcomes: [.failed("neural-engine load failed")], events: ["announce m neural-engine", "load neural-engine"]),
    .init(name: "a guard-thrown refusal fails the unit", entries: [.neuralEngine: .missing],
          failures: [.neuralEngine: [.refused]],
          outcomes: [.failed("m: the Neural Engine refused it: MPSGraph refused the graph")],
          events: ["announce m neural-engine", "load neural-engine"]),
    .init(name: "an engine refusal does not bar a GPU unit off the ladder", units: [.neuralEngine, .gpu],
          entries: [.neuralEngine: .missing, .gpu: .missing], failures: [.neuralEngine: [.refused]],
          ladders: [.gpu: .cpu],
          outcomes: [.failed("m: the Neural Engine refused it: MPSGraph refused the graph"), .nothingToCompile],
          events: ["announce m neural-engine", "load neural-engine"]),
    .init(name: "a unit above the ladder has nothing to compile", units: [.neuralEngine],
          entries: [.neuralEngine: .missing], ladders: [.neuralEngine: .gpu],
          outcomes: [.nothingToCompile], events: []),
    .init(name: "an engine refusal bars the GPU unit, unloaded, and not the CPU", units: [.neuralEngine, .gpu, .cpu],
          entries: [.neuralEngine: .missing, .gpu: .missing, .cpu: .missing], failures: [.neuralEngine: [.refused]],
          outcomes: [.failed("m: the Neural Engine refused it: MPSGraph refused the graph"), .barredByEngineRefusal, .compiled],
          events: ["announce m neural-engine", "load neural-engine", "announce m cpu", "load cpu"]),
    .init(name: "a plain engine failure bars nothing", units: [.neuralEngine, .gpu, .cpu],
          entries: [.neuralEngine: .missing, .gpu: .missing, .cpu: .missing], failures: [.neuralEngine: [.broken]],
          outcomes: [.failed("neural-engine load failed"), .compiled, .compiled],
          events: ["announce m neural-engine", "load neural-engine", "announce m gpu", "load gpu",
                   "announce m cpu", "load cpu"]),
    .init(name: "a GPU failure without an engine refusal is reported", units: [.neuralEngine, .gpu],
          entries: [.neuralEngine: .missing, .gpu: .missing], failures: [.neuralEngine: [.broken], .gpu: [.broken]],
          outcomes: [.failed("neural-engine load failed"), .failed("gpu load failed")],
          events: ["announce m neural-engine", "load neural-engine", "announce m gpu", "load gpu"]),
    .init(name: "false-alarm log lines fail nothing", entries: [.neuralEngine: .missing], alarms: true,
          outcomes: [.compiled], events: ["announce m neural-engine", "load neural-engine"]),
    .init(name: "a package no loader serves is not hosted", units: [.neuralEngine, .gpu], entries: [:], hosted: false,
          outcomes: [.failed("not hosted"), .failed("not hosted")], events: []),
]

@Test("compile reports one outcome per unit", arguments: compileRows)
func compileReportsOneOutcomePerUnit(_ row: CompileRow) async throws {
    let descriptor = try validDescriptor()
    let rig = CompileRig(row)
    let loaders = row.hosted ? ModelHostLoaders(backends: { _, _ in
        let preferred = ModelCompileAhead.pinnedUnit.flatMap { row.ladders[$0] } ?? .neuralEngine
        let (backend, _) = try await ModelComputeLadder.load(model: "m", preferring: preferred,
            recordingIn: ModelPlacements(), stoppingAt: { $0 is GuardRefusal }, entry: rig.entry) { unit in
            try rig.load(unit)
            return RigBackend()
        }
        return (backend, nil)
    }) : ModelHostLoaders()
    let compiles = await ModelCompileAhead.compile(descriptor, loaders: loaders, units: row.units) { model, unit in
        rig.note("announce \(model) \(unit.rawValue)")
    }
    #expect(compiles.map(\.model) == row.units.map { _ in descriptor.packageID })
    #expect(compiles.map(\.unit) == row.units)
    #expect(compiles.map(\.outcome) == row.outcomes)
    #expect(rig.events == row.events)
}

struct ModelCompileRow: Sendable, CustomTestStringConvertible {
    var name: String
    var encoders: [String] = []
    var scorers: [String] = []
    var entry: ModelCompiledEntry
    var outcome: ModelUnitCompile.Outcome
    var events: [String]
    var testDescription: String { name }
}

private let modelCompileRows: [ModelCompileRow] = [
    .init(name: "a span encoder whose entry is missing is compiled", encoders: ["m"], entry: .missing,
          outcome: .compiled, events: ["announce m neural-engine", "load neural-engine"]),
    .init(name: "a span encoder whose entry is in place is already compiled", encoders: ["m"], entry: .inPlace,
          outcome: .alreadyCompiled, events: ["load neural-engine"]),
    .init(name: "a pair scorer whose entry is missing is compiled", scorers: ["m"], entry: .missing,
          outcome: .compiled, events: ["announce m neural-engine", "load neural-engine"]),
    .init(name: "a pair scorer whose entry is in place is already compiled", scorers: ["m"], entry: .inPlace,
          outcome: .alreadyCompiled, events: ["load neural-engine"]),
    .init(name: "an id in neither map is not hosted", encoders: ["other"], scorers: ["other"], entry: .missing,
          outcome: .failed("not hosted"), events: []),
    .init(name: "an id in both maps is not hosted", encoders: ["m"], scorers: ["m"], entry: .missing,
          outcome: .failed("not hosted"), events: []),
]

@Test("compile by model id loads the one span encoder or pair scorer hosted under it", arguments: modelCompileRows)
func compileByModelID(_ row: ModelCompileRow) async {
    let rig = CompileRig(.init(name: row.name, entries: [.neuralEngine: row.entry], outcomes: [], events: []))
    let encoder: ModelHostLoaders.SpanEncoderLoader = { model, unit in
        try await ModelComputeLadder.load(model: model, preferring: unit, recordingIn: ModelPlacements(),
                                          entry: rig.entry) { try rig.load($0); return RefusingSpanEncoder() }.value
    }
    let scorer: ModelHostLoaders.PairScorerLoader = { model, unit in
        try await ModelComputeLadder.load(model: model, preferring: unit, recordingIn: ModelPlacements(),
                                          entry: rig.entry) { try rig.load($0); return RefusingPairScorer() }.value
    }
    let loaders = ModelHostLoaders(spanEncoders: Dictionary(uniqueKeysWithValues: row.encoders.map { ($0, encoder) }),
                                   pairScorers: Dictionary(uniqueKeysWithValues: row.scorers.map { ($0, scorer) }))
    let compiles = await ModelCompileAhead.compile(model: "m", loaders: loaders, units: [.neuralEngine]) { model, unit in
        rig.note("announce \(model) \(unit.rawValue)")
    }
    #expect(compiles == [ModelUnitCompile(model: "m", unit: .neuralEngine, outcome: row.outcome)])
    #expect(rig.events == row.events)
}

@Test("an engine refusal earlier in the process bars a GPU unit before its load runs")
func anEngineRefusalInProcessBarsTheGPU() async {
    let rig = CompileRig(.init(name: "refused in process", entries: [.gpu: .missing], outcomes: [], events: []))
    let compiles = await ModelCompileAhead.compileUnits(model: "m", units: [.gpu], announce: { model, unit in
        rig.note("announce \(model) \(unit.rawValue)")
    }, refusedInProcess: { true }) { _ in
        _ = try await ModelComputeLadder.load(model: "m", preferring: .neuralEngine, recordingIn: ModelPlacements(),
                                              entry: rig.entry) { try rig.load($0) }
    }
    #expect(compiles == [ModelUnitCompile(model: "m", unit: .gpu, outcome: .barredByEngineRefusal)])
    #expect(rig.events == [])
}

@Test("the compile-ahead queue runs each unit once, one at a time, and says when it is idle")
func theQueueRunsSeriallyOnceEach() async {
    await ModelCompileAheadQueue().whenIdle()
    let queue = ModelCompileAheadQueue(), rig = CompileRig(.init(name: "queue", entries: [:], outcomes: [], events: []))
    let gate = RefusalGate()
    await queue.enqueue(model: "a", unit: .neuralEngine) {
        rig.note("a start")
        await gate.wait()
        rig.note("a end")
        return []
    }
    await queue.enqueue(model: "a", unit: .neuralEngine) { rig.note("a again"); return [] }
    await queue.enqueue(model: "b", unit: .gpu) { rig.note("b"); return [] }
    await queue.enqueue(model: "b", unit: .gpu) { rig.note("b again"); return [] }
    #expect(await queue.queued() == ["a@neural-engine", "b@gpu"])
    await gate.open()
    await queue.whenIdle()
    #expect(rig.events == ["a start", "a end", "b"])
    #expect(await queue.queued() == [])
    await queue.enqueue(model: "a", unit: .neuralEngine) { rig.note("a later"); return [] }
    await queue.whenIdle()
    #expect(rig.events == ["a start", "a end", "b", "a later"])
}

@Test("the compile-ahead queue survives a cancelled job")
func theQueueSurvivesACancelledJob() async {
    let queue = ModelCompileAheadQueue(), rig = CompileRig(.init(name: "queue", entries: [:], outcomes: [], events: []))
    let gate = RefusalGate()
    await queue.enqueue(model: "a", unit: .neuralEngine) {
        rig.note("a start")
        await gate.wait()
        withUnsafeCurrentTask { $0?.cancel() }
        guard !Task.isCancelled else { return [] }
        rig.note("a end")
        return []
    }
    await queue.enqueue(model: "b", unit: .gpu) { rig.note("b"); return [] }
    #expect(await queue.queued() == ["a@neural-engine", "b@gpu"])
    await gate.open()
    await queue.whenIdle()
    #expect(rig.events == ["a start", "b"])
    #expect(await queue.queued() == [])
    await queue.enqueue(model: "c", unit: .cpu) {
        rig.note("c start")
        withUnsafeCurrentTask { $0?.cancel() }
        return []
    }
    await queue.whenIdle()
    #expect(await queue.queued() == [])
    await queue.enqueue(model: "c", unit: .cpu) { rig.note("c again"); return [] }
    await queue.whenIdle()
    #expect(rig.events == ["a start", "b", "c start", "c again"])
}

@Test("queue completion delivers results to retained hooks before the next job and idle", arguments: [
    ModelUnitCompile.Outcome.compiled, .alreadyCompiled, .failed("compile failed"),
])
func queueCompletionHooks(_ outcome: ModelUnitCompile.Outcome) async {
    let queue = ModelCompileAheadQueue()
    let rig = CompileRig(.init(name: "hooks", entries: [:], outcomes: [], events: []))
    let entered = AsyncStream.makeStream(of: Void.self)
    let gate = RefusalGate()
    let removed = queue.onCompiled { _, _, _ in rig.note("removed") }
    queue.removeOnCompiled(removed)
    queue.onCompiled { model, unit, compiles in
        rig.note("hook \(model) \(unit.rawValue) \(compiles == [ModelUnitCompile(model: "a", unit: .gpu, outcome: outcome)])")
        entered.continuation.yield()
        await gate.wait()
        rig.note("hook ended")
    }
    await queue.enqueue(model: "a", unit: .gpu) { [ModelUnitCompile(model: "a", unit: .gpu, outcome: outcome)] }
    for await _ in entered.stream { break }
    await queue.enqueue(model: "b", unit: .cpu) { rig.note("next job"); return [] }
    #expect(rig.events == ["hook a gpu true"])
    await gate.open()
    await queue.whenIdle()
    #expect(Array(rig.events.prefix(3)) == ["hook a gpu true", "hook ended", "next job"])
    #expect(!rig.events.contains("removed"))
}

@Test("holdsJob counts waiting and running jobs but not their hooks")
func holdsJob() async {
    let queue = ModelCompileAheadQueue()
    let rig = CompileRig(.init(name: "holds", entries: [:], outcomes: [], events: []))
    let gate = RefusalGate()
    queue.onCompiled { model, unit, _ in
        if model == "model-a" {
            #expect(await queue.holdsJob(for: "model-a") == (unit == .neuralEngine))
        } else {
            #expect(await queue.holdsJob(for: "model-b") == false)
            if rig.events.filter({ $0 == "b run" }).count == 1 {
                await queue.enqueue(model: "model-b", unit: .cpu) { rig.note("b run"); return [] }
                #expect(await queue.holdsJob(for: "model-b") == true)
                #expect(rig.events.filter({ $0 == "b run" }).count == 1)
            }
        }
    }
    queue.onCompiled { model, _, _ in
        if model == "model-b" { rig.note("b hook ended") }
    }
    await queue.enqueue(model: "model-a", unit: .neuralEngine) {
        await gate.wait()
        return []
    }
    await queue.enqueue(model: "model-a", unit: .gpu) { [] }
    await queue.enqueue(model: "model-b", unit: .cpu) { rig.note("b run"); return [] }
    #expect(await queue.holdsJob(for: "model-a") == true)
    #expect(await queue.holdsJob(for: "model-b") == true)
    await gate.open()
    await queue.whenIdle()
    #expect(await queue.holdsJob(for: "model-a") == false)
    #expect(await queue.holdsJob(for: "model-b") == false)
    #expect(rig.events == ["b run", "b hook ended", "b run", "b hook ended"])
}

private struct GuardRefusal: Error, CustomStringConvertible {
    var description: String { "MPSGraph refused the graph" }
}

private struct RigFailure: Error, CustomStringConvertible {
    let unit: ModelComputeUnit
    var description: String { "\(unit.rawValue) load failed" }
}

private final class CompileRig: @unchecked Sendable {
    private let lock = NSLock()
    private var entries: [ModelComputeUnit: ModelCompiledEntry]
    private var failures: [ModelComputeUnit: [CompileRow.Failure]]
    private var log: [String] = []
    private let clears: Bool
    private let alarms: Bool

    init(_ row: CompileRow) {
        entries = row.entries
        failures = row.failures
        clears = row.clears
        alarms = row.alarms
    }

    var events: [String] { lock.withLock { log } }

    func note(_ event: String) { lock.withLock { log.append(event) } }

    func entry(_ unit: ModelComputeUnit) -> ModelCompiledEntry { lock.withLock { entries[unit] ?? .none } }

    func load(_ unit: ModelComputeUnit) throws {
        note("load \(unit.rawValue)")
        if alarms {
            FileHandle.standardError.write(Data(("XPC_ERROR_CONNECTION_INTERRUPTED\nFAILED removing Code=4\n"
                + "Error executing query: 51\n").utf8))
        }
        let failure: CompileRow.Failure? = lock.withLock {
            failures[unit]?.isEmpty == false ? failures[unit]?.removeFirst() : nil
        }
        guard let failure else { return }
        if clears { lock.withLock { entries[unit] = .missing } }
        if failure == .refused { throw GuardRefusal() }
        throw RigFailure(unit: unit)
    }
}

private struct RigBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.inferenceFailed }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.inferenceFailed }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}
