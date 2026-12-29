import Foundation
import Testing
@testable import ModelRuntimeKit

/// The compute ladder: every model load starts at its preferred unit and
/// moves down, neural-engine, gpu, cpu, recording why. Driven by scripted
/// rungs; no real model is loaded. Rust twin: `model_runtime_kit` ladder tests.

/// The rungs a scripted load was asked for, in order.
private final class Rungs: @unchecked Sendable {
    private let lock = NSLock()
    private var units: [ModelComputeUnit] = []
    var asked: [ModelComputeUnit] { lock.withLock { units } }
    func ask(_ unit: ModelComputeUnit) { lock.withLock { units.append(unit) } }
}

private struct RungFailed: Error, Equatable, CustomStringConvertible {
    let unit: ModelComputeUnit
    var description: String { "\(unit.rawValue) load failed" }
}

/// The compute-unit spellings and fallback ladders round-trip in declared order.
@Test func theLadderOrderAndSpelling() {
    #expect(ModelComputeUnit.allCases.map(\.rawValue) == ["neural-engine", "gpu", "cpu"])
    #expect(ModelComputeUnit(rawValue: "neural_engine") == nil)
    for unit in ModelComputeUnit.allCases {
        #expect(ModelComputeUnit(rawValue: unit.rawValue) == unit)
    }
    #expect(ModelComputeUnit.neuralEngine.fallbackOrder == [.neuralEngine, .gpu, .cpu])
    #expect(ModelComputeUnit.gpu.fallbackOrder == [.gpu, .cpu])
    #expect(ModelComputeUnit.cpu.fallbackOrder == [.cpu])
}

@Test("a ladder stopping at an engine refusal loads nothing on a later unit; another engine failure walks on")
func aStoppingLadderEndsAtTheEngine() async throws {
    let placements = ModelPlacements()
    var units: [ModelComputeUnit] = []
    let refusal = NSError(domain: "com.apple.CoreAI", code: 54, userInfo: [NSLocalizedDescriptionKey: "no ANE resources"])
    await #expect(throws: ModelEngineRefusal(model: "arctic finder member age", reason: ModelComputeLadder.reason(refusal))) {
        _ = try await ModelComputeLadder.load(model: "arctic finder member age", preferring: .neuralEngine,
                                              recordingIn: placements, stoppingAt: { $0 as NSError == refusal }) { unit -> Int in
            units.append(unit)
            throw refusal
        }
    }
    #expect(units == [.neuralEngine] && placements.all().isEmpty)
    // An engine failure that is no refusal (a broken asset) walks on to the GPU.
    let broken = NSError(domain: "test", code: 1, userInfo: [NSLocalizedDescriptionKey: "no entrypoint"])
    let (walked, lower) = try await ModelComputeLadder.load(model: "member", preferring: .neuralEngine, recordingIn: placements,
                                                            stoppingAt: { $0 as NSError == refusal }) { unit -> String in
        if unit == .neuralEngine { throw broken }
        return unit.rawValue
    }
    #expect(walked == "gpu" && lower.unit == .gpu && lower.fellBack)
    // A GPU-first load never meets the engine, so the rule does not touch it.
    let (value, placement) = try await ModelComputeLadder.load(model: "judge", preferring: .gpu, recordingIn: placements,
                                                               stoppingAt: { _ in true }) { unit in unit.rawValue }
    #expect(value == "gpu" && placement.unit == .gpu && !placement.fellBack)
}

@Test("a GPU failure loads on the CPU")
func aGPUFailureLoadsOnTheCPU() async throws {
    let rungs = Rungs(), placements = ModelPlacements()
    let (value, placement) = try await ModelComputeLadder.load(model: "judge heads", preferring: .gpu, recordingIn: placements) { unit in
        rungs.ask(unit)
        guard unit == .cpu else { throw RungFailed(unit: unit) }
        return "cpu"
    }
    #expect(value == "cpu")
    #expect(rungs.asked == [.gpu, .cpu])
    #expect(placement == ModelPlacement(model: "judge heads", requestedUnit: .gpu, unit: .cpu, fallbackReason: "gpu: gpu load failed"))
    #expect(placements.all() == [placement])
}

@Test("every unit failing throws the last error and records nothing")
func everyUnitFailingThrowsTheLastError() async throws {
    let rungs = Rungs(), placements = ModelPlacements()
    await #expect(throws: RungFailed(unit: .cpu)) {
        _ = try await ModelComputeLadder.load(model: "tiny", preferring: .neuralEngine, recordingIn: placements) { unit -> Int in
            rungs.ask(unit)
            throw RungFailed(unit: unit)
        }
    }
    #expect(rungs.asked == [.neuralEngine, .gpu, .cpu])
    #expect(placements.all().isEmpty)
}

struct EntryLadderRow: Sendable, CustomTestStringConvertible {
    enum Scope: Sendable { case outside, capturing, pinned(ModelComputeUnit) }
    var name: String
    var scope: Scope
    var preferred: ModelComputeUnit = .neuralEngine
    var excluding: Set<ModelComputeUnit> = []
    var entries: [ModelComputeUnit: ModelCompiledEntry]
    var failing: Set<ModelComputeUnit> = []
    var assetFailing: Set<ModelComputeUnit> = []
    var result: String
    var tried: [ModelComputeUnit]
    var noted: [ModelComputeUnit] = []
    var announced: [ModelComputeUnit] = []
    var pinOutcome: ModelUnitCompile.Outcome = .compiled
    var thrownRung: ModelComputeUnit? = nil
    var testDescription: String { name }
}

private let entryLadderRows: [EntryLadderRow] = [
    .init(name: "entry in place in scope: the rung is tried", scope: .capturing, entries: [.neuralEngine: .inPlace],
          result: "neural-engine (no fallback)", tried: [.neuralEngine]),
    .init(name: "capture unreadable engine: attempted, failure recorded, GPU succeeds", scope: .capturing,
          entries: [.neuralEngine: .unreadable], failing: [.neuralEngine],
          result: "gpu (neural-engine: neural-engine load failed)", tried: [.neuralEngine, .gpu]),
    .init(name: "entry missing in scope: skipped, reason recorded, unit noted", scope: .capturing,
          entries: [.neuralEngine: .missing],
          result: "gpu (neural-engine: compiled entry missing; compiling ahead)", tried: [.gpu], noted: [.neuralEngine]),
    .init(name: "a skip joins the refusals", scope: .capturing, entries: [.neuralEngine: .missing], failing: [.gpu],
          result: "cpu (neural-engine: compiled entry missing; compiling ahead; gpu: gpu load failed)", tried: [.gpu, .cpu],
          noted: [.neuralEngine]),
    .init(name: "entry missing outside any scope: skipped, not compiled at use, lands on the GPU", scope: .outside,
          entries: [.neuralEngine: .missing],
          result: "gpu (neural-engine: compiled entry missing; not compiled at use)", tried: [.gpu]),
    .init(name: "engine and GPU missing outside any scope: both skipped, not compiled at use, lands on the CPU", scope: .outside,
          entries: [.neuralEngine: .missing, .gpu: .missing],
          result: "cpu (neural-engine: compiled entry missing; not compiled at use; gpu: compiled entry missing; not compiled at use)",
          tried: [.cpu]),
    .init(name: "entry unreadable outside any scope: the rung is tried", scope: .outside,
          entries: [.neuralEngine: .unreadable], result: "neural-engine (no fallback)", tried: [.neuralEngine]),
    .init(name: "every unit missing outside any scope: no rung, every skipped unit's reason", scope: .outside,
          entries: [.neuralEngine: .missing, .gpu: .missing, .cpu: .missing],
          result: "no rung: neural-engine: compiled entry missing; not compiled at use; "
              + "gpu: compiled entry missing; not compiled at use; cpu: compiled entry missing; not compiled at use",
          tried: []),
    .init(name: "missing GPU and failed CPU in scope: waiting with both reasons", scope: .capturing, preferred: .gpu,
          entries: [.gpu: .missing], failing: [.gpu, .cpu],
          result: "waiting m: gpu: compiled entry missing; compiling ahead; cpu: cpu load failed",
          tried: [.cpu], noted: [.gpu]),
    .init(name: "missing GPU and CPU asset failure in scope: off with the asset failure, GPU still noted",
          scope: .capturing, preferred: .gpu, entries: [.gpu: .missing], assetFailing: [.cpu],
          result: "assetMismatch", tried: [.cpu], noted: [.gpu]),
    .init(name: "engine missing, GPU asset failure, CPU missing in scope: off without trying the CPU, both noted",
          scope: .capturing, entries: [.neuralEngine: .missing, .cpu: .missing], assetFailing: [.gpu],
          result: "assetMismatch", tried: [.gpu], noted: [.neuralEngine, .cpu]),
    .init(name: "asset failure in scope with no missing entry: walks on", scope: .capturing, entries: [:],
          assetFailing: [.neuralEngine], result: "gpu (neural-engine: assetMismatch)", tried: [.neuralEngine, .gpu]),
    .init(name: "engine asset failure before a missing GPU in scope: walks on to the CPU", scope: .capturing,
          entries: [.gpu: .missing], assetFailing: [.neuralEngine],
          result: "cpu (neural-engine: assetMismatch; gpu: compiled entry missing; compiling ahead)",
          tried: [.neuralEngine, .cpu], noted: [.gpu]),
    .init(name: "missing GPU and failed CPU outside scope: GPU skipped, last error", scope: .outside, preferred: .gpu,
          entries: [.gpu: .missing], failing: [.gpu, .cpu], result: "cpu load failed", tried: [.cpu], thrownRung: .cpu),
    .init(name: "every unit skipped: waiting", scope: .capturing,
          entries: [.neuralEngine: .missing, .gpu: .missing, .cpu: .missing],
          result: "waiting m: compiled entry missing; compiling ahead", tried: [], noted: [.neuralEngine, .gpu, .cpu]),
    .init(name: "pinned on the preferred unit, in place: already compiled, recorded with no reason",
          scope: .pinned(.neuralEngine),
          entries: [.neuralEngine: .inPlace], result: "neural-engine (no fallback)", tried: [.neuralEngine],
          pinOutcome: .alreadyCompiled),
    .init(name: "pinned, none: nothing to compile", scope: .pinned(.neuralEngine), entries: [:],
          result: "nothing to compile", tried: []),
    .init(name: "pinned GPU from a preferred engine, missing: compiled on that unit only, recorded with the pinned reason",
          scope: .pinned(.gpu), entries: [.neuralEngine: .missing, .gpu: .missing],
          result: "gpu (neural-engine: pinned compile of gpu)", tried: [.gpu], announced: [.gpu]),
    .init(name: "pinned unreadable engine: announced and compiled", scope: .pinned(.neuralEngine),
          entries: [.neuralEngine: .unreadable], result: "neural-engine (no fallback)", tried: [.neuralEngine],
          announced: [.neuralEngine]),
    .init(name: "pinned unreadable engine: attempt error thrown", scope: .pinned(.neuralEngine),
          entries: [.neuralEngine: .unreadable], failing: [.neuralEngine], result: "neural-engine load failed",
          tried: [.neuralEngine], announced: [.neuralEngine], thrownRung: .neuralEngine),
    .init(name: "pinned to a unit not in the ladder: nothing to compile", scope: .pinned(.neuralEngine), preferred: .gpu,
          entries: [.neuralEngine: .missing], result: "nothing to compile", tried: []),
    .init(name: "resident walk, engine and GPU missing outside any scope: never the CPU, no rung with both reasons",
          scope: .outside, excluding: [.cpu], entries: [.neuralEngine: .missing, .gpu: .missing],
          result: "no rung: neural-engine: compiled entry missing; not compiled at use; gpu: compiled entry missing; not compiled at use",
          tried: []),
    .init(name: "resident walk, engine and GPU missing in scope: both noted, waiting, never the CPU",
          scope: .capturing, excluding: [.cpu], entries: [.neuralEngine: .missing, .gpu: .missing],
          result: "waiting m: compiled entry missing; compiling ahead", tried: [], noted: [.neuralEngine, .gpu]),
    .init(name: "resident walk, engine missing, GPU fails outside any scope: the GPU's error, never the CPU",
          scope: .outside, excluding: [.cpu], entries: [.neuralEngine: .missing], failing: [.gpu],
          result: "gpu load failed", tried: [.gpu], thrownRung: .gpu),
    .init(name: "empty resident walk outside any scope: CPU preferred and excluded, no rung naming the CPU",
          scope: .outside, preferred: .cpu, excluding: [.cpu], entries: [:],
          result: "no rung: cpu: not tried for a resident base", tried: []),
    .init(name: "empty resident walk in scope: no rung naming the CPU, never waiting, nothing noted",
          scope: .capturing, preferred: .cpu, excluding: [.cpu], entries: [:],
          result: "no rung: cpu: not tried for a resident base", tried: [], noted: []),
    .init(name: "resident walk pinned to the CPU: nothing to compile", scope: .pinned(.cpu), excluding: [.cpu],
          entries: [.cpu: .missing], result: "nothing to compile", tried: []),
]

@Test("the ladder reads compiled entries on every walk", arguments: entryLadderRows)
func theLadderReadsEntriesInAScope(_ row: EntryLadderRow) async {
    let rungs = Rungs(), announced = Rungs(), placements = ModelPlacements()
    let pinned: ModelComputeUnit? = if case .pinned(let unit) = row.scope { unit } else { nil }
    let pin = ModelCompileAhead.Pin(unit: pinned ?? .cpu) { model, unit in if model == "m" { announced.ask(unit) } }
    var thrownRung: ModelComputeUnit?
    var returned: ModelPlacement?
    let load: () async -> String = {
        do {
            let (value, placement) = try await ModelComputeLadder.load(model: "m", preferring: row.preferred,
                recordingIn: placements, excluding: row.excluding, entry: { unit in
                    #expect(!row.excluding.contains(unit))
                    return row.entries[unit] ?? .none
                }) { unit in
                rungs.ask(unit)
                if row.failing.contains(unit) { throw RungFailed(unit: unit) }
                if row.assetFailing.contains(unit) { throw RuntimeFailure.assetMismatch }
                return unit.rawValue
            }
            returned = placement
            return "\(value) (\(placement.fallbackReason ?? "no fallback"))"
        } catch let noRung as ModelComputeLadder.NoRung {
            return "no rung: \(noRung.reason)"
        } catch let waiting as ModelCompileAhead.Waiting {
            return "waiting \(waiting.model): \(waiting.reason)"
        } catch let failure as RungFailed {
            thrownRung = failure.unit
            return "\(failure)"
        } catch {
            return error is ModelCompileAhead.NothingToCompile ? "nothing to compile" : "\(error)"
        }
    }
    let (result, noted) = await walk(row.scope, pin: pin, load)
    #expect(result == row.result)
    #expect(rungs.asked == row.tried)
    #expect(noted == row.noted)
    #expect(announced.asked == row.announced)
    #expect(pin.outcome == row.pinOutcome)
    #expect(thrownRung == row.thrownRung)
    #expect(placements.all() == (returned.map { [$0] } ?? []))
}

private func walk(_ scope: EntryLadderRow.Scope, pin: ModelCompileAhead.Pin,
                  _ load: () async -> String) async -> (String, [ModelComputeUnit]) {
    switch scope {
    case .outside:
        return (await load(), [])
    case .capturing:
        let (value, missing) = await ModelCompileAhead.capturingMissing(load)
        return (value, missing)
    case .pinned:
        return (await ModelCompileAhead.$pin.withValue(pin) { await load() }, [])
    }
}

struct PinnedRetryRow: Sendable, CustomTestStringConvertible {
    var name: String
    var refuses: Bool
    var result: String
    var tried: [ModelComputeUnit]
    var announced: [ModelComputeUnit]
    var outcome: ModelUnitCompile.Outcome?
    var testDescription: String { name }
}

@Test("a pinned in-place attempt that fails retries as a compile, unless the engine refused", arguments: [
    PinnedRetryRow(name: "engine refusal: ends the load, no retry", refuses: true,
                   result: "refused m: plan refused", tried: [.neuralEngine], announced: [], outcome: nil),
    PinnedRetryRow(name: "plain failure, entry now missing: announced, compiled on the retry", refuses: false,
                   result: "neural-engine", tried: [.neuralEngine, .neuralEngine], announced: [.neuralEngine],
                   outcome: .compiled),
])
func aPinnedRefusalEndsBeforeAnyRetry(_ row: PinnedRetryRow) async {
    let rungs = Rungs(), announced = Rungs(), placements = ModelPlacements()
    let pin = ModelCompileAhead.Pin(unit: .neuralEngine) { model, unit in if model == "m" { announced.ask(unit) } }
    let result: String = await ModelCompileAhead.$pin.withValue(pin) {
        do {
            return try await ModelComputeLadder.load(model: "m", preferring: .neuralEngine, recordingIn: placements,
                entry: { $0 == .neuralEngine ? (rungs.asked.isEmpty ? .inPlace : .missing) : .none }) { unit in
                rungs.ask(unit)
                guard rungs.asked.count > 1 else {
                    if row.refuses { throw ModelEngineRefusal(model: "m", reason: "plan refused") }
                    throw RungFailed(unit: unit)
                }
                return unit.rawValue
            }.value
        } catch let refused as ModelEngineRefusal {
            return "refused \(refused.model): \(refused.reason)"
        } catch {
            return "\(error)"
        }
    }
    #expect(result == row.result)
    #expect(rungs.asked == row.tried)
    #expect(announced.asked == row.announced)
    if let outcome = row.outcome { #expect(pin.outcome == outcome) }
    #expect(placements.all() == (row.outcome == nil ? []
        : [ModelPlacement(model: "m", requestedUnit: .neuralEngine, unit: .neuralEngine, fallbackReason: nil)]))
}
