#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
@testable import ModelRuntimeKit
import Synchronization
import Testing
@testable import ModelRuntimeKitProviders

/// The Core AI load on the compute ladder (`CoreAIModelLoad`), driven by
/// scripted rungs and a scripted engine guard; no real model is loaded. The
/// guard is process-wide, so these tests run one at a time and put it back.
/// The Rust port has no Neural Engine rung and no twin.
@Suite("Core AI model load", .serialized)
struct CoreAIModelLoadTests {
    struct MultiLoadRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let refusingIndex: Int?
        let rule: ModelProcessPolicy.EngineRefusalRule
        let unit: ModelComputeUnit?
        let compiles: Int
        let notes: Int
    }

    @Test("multiple assets share one guarded ladder walk", arguments: [
        MultiLoadRow(testDescription: "engine succeeds", refusingIndex: nil, rule: .fallBack,
                     unit: .neuralEngine, compiles: 1, notes: 0),
        MultiLoadRow(testDescription: "second asset falls back", refusingIndex: 1, rule: .fallBack,
                     unit: .gpu, compiles: 2, notes: 0),
        MultiLoadRow(testDescription: "wait, first asset refuses", refusingIndex: 0, rule: .wait,
                     unit: nil, compiles: 1, notes: 1),
        MultiLoadRow(testDescription: "wait, second asset refuses", refusingIndex: 1, rule: .wait,
                     unit: nil, compiles: 1, notes: 1),
    ])
    func multipleAssetsShareOneLadder(_ row: MultiLoadRow) async throws {
        let assets = [try coreAILoadAsset(), try coreAILoadAsset()]
        defer { for asset in assets { try? FileManager.default.removeItem(at: asset.deletingLastPathComponent()) } }
        let scripted = ScriptedGuard(refuses: false, refusingAsset: row.refusingIndex.map { assets[$0] })
        let placements = ModelPlacements(), units = UnitLog(), active = Mutex<[[URL]]>([])
        var notes = 0
        let result: Result<String, any Error> = await withEngineGuard(scripted) {
            do {
                return .success(try await CoreAIModelLoad.load(
                    assets, name: "member", preferring: .neuralEngine, recordingIn: placements,
                    rule: row.rule, gpuFirst: [], startUnit: nil, refusedInProcess: { false },
                    noteRefusal: { notes += 1 }) { options in
                        active.withLock { $0.append(scripted.activeAssets) }
                        return units.append(options) == 1 ? "engine" : "gpu"
                    })
            } catch {
                return .failure(error)
            }
        }
        #expect(scripted.assets == assets)
        #expect(units.count == row.compiles && notes == row.notes)
        #expect(active.withLock { $0 } == (row.compiles == 2 ? [assets, []] : [assets]))
        if let unit = row.unit {
            #expect(try result.get() == (unit == .gpu ? "gpu" : "engine"))
            #expect(placements.all().map(\.unit) == [unit])
            #expect(placements.all().map(\.requestedUnit) == [.neuralEngine])
            if unit == .gpu {
                #expect(placements.all().first?.fallbackReason?.hasPrefix("neural-engine: ") == true)
            } else {
                #expect(placements.all().first?.fallbackReason == nil)
            }
        } else {
            #expect(throws: ModelEngineRefusal.self) { try result.get() }
            #expect(placements.all().isEmpty)
        }
    }

    @Test("an engine-refused compile loads on the GPU, with the fallback recorded")
    func anEngineRefusalLoadsOnTheGPU() async throws {
        let url = try coreAILoadAsset()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let scripted = ScriptedGuard(refuses: true), placements = ModelPlacements(), units = UnitLog()
        let value = try await withEngineGuard(scripted) {
            try await CoreAIModelLoad.load(url, name: "gliclass finder member age", preferring: .neuralEngine,
                                           recordingIn: placements, rule: .fallBack, gpuFirst: [],
                                           refusedInProcess: { false }) { options in
                // The guard discards the engine rung's program; the GPU rung's is used.
                units.append(options) == 1 ? "a GPU program under the engine's label" : "the GPU rung's program"
            }
        }
        #expect(value == "the GPU rung's program")
        // The guard ran for the engine rung only; the GPU rung asks for no engine.
        #expect(scripted.count == 1 && units.count == 2)
        #expect(placements.all() == [ModelPlacement(model: "gliclass finder member age", requestedUnit: .neuralEngine,
            unit: .gpu, fallbackReason: "neural-engine: the Neural Engine refused the compile of model.aimodel (transient)")])
    }

    @Test("CoreAIModelLoad under the wait rule: a refused engine stops the load, a GPU-first name starts at the GPU, a GPU rung after a refusal is barred")
    func theLoadFollowsTheProcessRules() async throws {
        let url = try coreAILoadAsset()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let refusal = NSError(domain: "com.apple.CoreAI", code: 54,
                              userInfo: [NSLocalizedDescriptionKey: "Program load failed — no ANE resources (transient; retry)"])
        let units = UnitLog()
        try await withEngineGuard(nil) {
            var notes = 0
            await #expect(throws: ModelEngineRefusal.self) {
                _ = try await CoreAIModelLoad.load(url, name: "member", preferring: .neuralEngine, recordingIn: ModelPlacements(),
                                                   rule: .wait, gpuFirst: [], refusedInProcess: { false },
                                                   noteRefusal: { notes += 1 }) { options -> Int in
                    units.append(options); throw refusal
                }
            }
            #expect(units.count == 1 && notes == 1)
            let fallen = try await CoreAIModelLoad.load(url, name: "member", preferring: .neuralEngine, recordingIn: ModelPlacements(),
                                                        rule: .fallBack, gpuFirst: [], refusedInProcess: { true }) { options -> Int in
                if units.append(options) == 2 { throw refusal }
                return 7
            }
            #expect(fallen == 7 && units.count == 3)
            _ = try await CoreAIModelLoad.load(url, name: "judge", preferring: .neuralEngine, recordingIn: ModelPlacements(),
                                               rule: .wait, gpuFirst: ["judge"], refusedInProcess: { false }) { options -> Int in
                units.append(options); return 1
            }
            #expect(units.count == 4)
            let barred = ModelEngineRefusal(model: "tiny", reason: "the Neural Engine refused a model earlier in this process, "
                + "which loads nothing on the GPU after that; a fresh process runs it")
            await #expect(throws: barred) {
                _ = try await CoreAIModelLoad.load(url, name: "tiny", preferring: .gpu, recordingIn: ModelPlacements(),
                                                   rule: .wait, gpuFirst: [], refusedInProcess: { true },
                                                   noteRefusal: { notes += 1 }) { options -> Int in
                    units.append(options); return 1
                }
            }
            #expect(units.count == 4 && notes == 1)
        }
    }

    @Test("an engine resource error thrown by Core AI (Code=54) loads on the GPU")
    func aThrownEngineRefusalLoadsOnTheGPU() async throws {
        let url = try coreAILoadAsset()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let placements = ModelPlacements(), units = UnitLog()
        let value = try await withEngineGuard(nil) {
            try await CoreAIModelLoad.load(url, name: "arctic finder member age", preferring: .neuralEngine,
                                           recordingIn: placements, rule: .fallBack, gpuFirst: [],
                                           refusedInProcess: { false }) { options -> String in
                if units.append(options) == 1 {
                    throw NSError(domain: "com.apple.CoreAI", code: 54,
                                  userInfo: [NSLocalizedDescriptionKey: "Program load failed — no ANE resources (transient; retry)"])
                }
                return "the GPU rung's program"
            }
        }
        #expect(value == "the GPU rung's program")
        #expect(placements.all().map(\.unit) == [.gpu])
        #expect(placements.all().first?.fallbackReason?.hasPrefix("neural-engine: ") == true)
        #expect(placements.all().first?.fallbackReason?.contains("no ANE resources") == true)
    }

    @Test("a GPU-preferred model never tries the engine")
    func aGPUPreferredModelNeverTriesTheEngine() async throws {
        let url = try coreAILoadAsset()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let scripted = ScriptedGuard(refuses: true), placements = ModelPlacements()
        let value = try await withEngineGuard(scripted) {
            try await CoreAIModelLoad.load(url, name: "judge base", preferring: .gpu, recordingIn: placements,
                                           rule: .fallBack, gpuFirst: [], refusedInProcess: { false }) { _ in "gpu" }
        }
        #expect(value == "gpu" && scripted.count == 0)
        #expect(placements.all() == [ModelPlacement(model: "judge base", requestedUnit: .gpu, unit: .gpu, fallbackReason: nil)])
    }

    @Test("a start unit floors the load: an engine-preferring load with start unit cpu asks for the CPU only")
    func aStartUnitFloorsTheLoad() async throws {
        let url = try coreAILoadAsset()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let placements = ModelPlacements(), units = UnitLog()
        let value = try await withEngineGuard(nil) {
            try await CoreAIModelLoad.load(url, name: "member", preferring: .neuralEngine, recordingIn: placements,
                                           rule: .wait, gpuFirst: [], startUnit: .cpu,
                                           refusedInProcess: { false }) { options -> String in
                units.append(options)
                return "loaded"
            }
        }
        #expect(value == "loaded" && units.count == 1)
        #expect(placements.all() == [ModelPlacement(model: "member", requestedUnit: .cpu, unit: .cpu, fallbackReason: nil)])
    }

    private struct EngineRungError: Error, CustomStringConvertible {
        let description: String
    }

    struct WaitRefusalRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let engineError: String
        let loadsOnGPU: Bool
        let notes: Int
    }

    @Test("under wait, Core AI's own GPU fallback walks on to the GPU unnoted; any other engine refusal stops the load",
          arguments: [
              WaitRefusalRow(testDescription: "Core AI fell back to the GPU",
                             engineError: "the Neural Engine refused the compile of model.aimodel (transient; retry later): "
                                 + "Full compile with ANE as preferred device failed. Falling back to full compile on GPU.; "
                                 + "the compile was discarded and 1 compiled cache entries removed",
                             loadsOnGPU: true, notes: 0),
              WaitRefusalRow(testDescription: "no ANE resources",
                             engineError: "Program load failed — no ANE resources (transient; retry)",
                             loadsOnGPU: false, notes: 1),
          ])
    func aWaitRefusalStopsUnlessCoreAIFellBack(_ row: WaitRefusalRow) async throws {
        let url = try coreAILoadAsset()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let placements = ModelPlacements(), units = UnitLog()
        var notes = 0
        let result: Result<String, any Error> = await withEngineGuard(nil) {
            do {
                return .success(try await CoreAIModelLoad.load(
                    url, name: "member", preferring: .neuralEngine, recordingIn: placements, rule: .wait, gpuFirst: [],
                    startUnit: nil, refusedInProcess: { false }, noteRefusal: { notes += 1 }) { options -> String in
                    if units.append(options) == 1 { throw EngineRungError(description: row.engineError) }
                    return "gpu"
                })
            } catch {
                return .failure(error)
            }
        }
        #expect(notes == row.notes)
        if row.loadsOnGPU {
            #expect(try result.get() == "gpu" && units.count == 2)
            #expect(placements.all().map(\.unit) == [.gpu])
            #expect(placements.all().map(\.fellBack) == [true])
        } else {
            #expect(throws: ModelEngineRefusal.self) { try result.get() }
            #expect(units.count == 1 && placements.all().isEmpty)
        }
    }

    struct FunctionLoadRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let guarded: Bool
        let throwingLoading: Int
        let value: String
        let opens: Int
        let insides: [Bool]
        let unit: ModelComputeUnit
        let fallbackFrom: String?
    }

    @Test("a rung's load is the open plus the loading under the engine guard; a loading that throws fails its rung",
          arguments: [
              FunctionLoadRow(testDescription: "guarded engine rung", guarded: true, throwingLoading: 0,
                              value: "engine model", opens: 1, insides: [true], unit: .neuralEngine, fallbackFrom: nil),
              FunctionLoadRow(testDescription: "engine loading throws", guarded: false, throwingLoading: 1,
                              value: "gpu model", opens: 2, insides: [false, false], unit: .gpu, fallbackFrom: "neural-engine"),
          ])
    func aRungLoadCoversTheLoading(_ row: FunctionLoadRow) async throws {
        let url = try coreAILoadAsset()
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let scripted = row.guarded ? ScriptedGuard(refuses: false) : nil
        let placements = ModelPlacements(), opens = UnitLog(), insides = Mutex([Bool]())
        let value = try await withEngineGuard(scripted) {
            try await CoreAIModelLoad.load([url], name: "member", preferring: .neuralEngine, recordingIn: placements,
                                           rule: .fallBack, gpuFirst: [], refusedInProcess: { false },
                                           opening: { options in opens.append(options) == 1 ? "engine model" : "gpu model" },
                                           loading: { (model: String) -> String in
                let count = insides.withLock { $0.append(scripted?.inside ?? false); return $0.count }
                if count == row.throwingLoading { throw NSError(domain: "Foundation._GenericObjCError", code: 0) }
                return model
            })
        }
        #expect(value == row.value)
        #expect(opens.count == row.opens)
        #expect(insides.withLock { $0 } == row.insides)
        #expect(placements.all().map(\.requestedUnit) == [.neuralEngine])
        #expect(placements.all().map(\.unit) == [row.unit])
        #expect(placements.all().map { $0.fallbackReason.map { String($0.prefix { $0 != ":" }) } } == [row.fallbackFrom])
    }

    struct MultiEntryRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let unit: ModelComputeUnit
        let first: ModelCompiledEntry
        let second: ModelCompiledEntry
        let expected: ModelCompiledEntry
        var firstHashBytes: Int? = nil
    }

    @Test("multiple assets combine their entries for the asked unit", arguments: [
        MultiEntryRow(testDescription: "engine, both in place", unit: .neuralEngine, first: .inPlace, second: .inPlace,
                      expected: .inPlace),
        MultiEntryRow(testDescription: "engine, in place and missing", unit: .neuralEngine, first: .inPlace,
                      second: .missing, expected: .missing),
        MultiEntryRow(testDescription: "GPU, both in place", unit: .gpu, first: .inPlace, second: .inPlace,
                      expected: .inPlace),
        MultiEntryRow(testDescription: "GPU, in place and missing", unit: .gpu, first: .inPlace, second: .missing,
                      expected: .missing),
        MultiEntryRow(testDescription: "engine, unreadable and in place", unit: .neuralEngine, first: .unreadable,
                      second: .inPlace, expected: .unreadable),
        MultiEntryRow(testDescription: "engine, unreadable and missing", unit: .neuralEngine, first: .unreadable,
                      second: .missing, expected: .unreadable),
        MultiEntryRow(testDescription: "GPU, unreadable and in place", unit: .gpu, first: .unreadable,
                      second: .inPlace, expected: .unreadable),
        MultiEntryRow(testDescription: "engine, wrong-size hash and in place", unit: .neuralEngine, first: .inPlace,
                      second: .inPlace, expected: .unreadable, firstHashBytes: 31),
    ])
    func multipleAssetEngineEntry(_ row: MultiEntryRow) throws {
        let first = try hashedAsset(entryInPlace: true)
        let second = try hashedAsset(entryInPlace: true)
        defer {
            try? FileManager.default.removeItem(at: first.cache.deletingLastPathComponent())
            try? FileManager.default.removeItem(at: second.cache.deletingLastPathComponent())
        }
        if let count = row.firstHashBytes {
            try Data(count: count).write(to: first.asset.appendingPathComponent("main.hash"))
        }
        for (asset, state) in [(first.asset, row.first), (second.asset, row.second)] {
            let hash = asset.appendingPathComponent("main.hash")
            if state == .unreadable { try FileManager.default.removeItem(at: hash) }
        }
        let entry = CoreAIModelLoad.$unitEntryReader.withValue({ asset, unit in
            unit == row.unit && (asset == first.asset ? row.first == .inPlace : row.second == .inPlace)
        }) {
            CoreAIModelLoad.unitEntry(row.unit, assets: [first.asset, second.asset], cacheRoot: first.cache)
        }
        #expect(entry == row.expected)
    }

    @Test("no assets have no engine entry to check")
    func emptyAssetEngineEntry() {
        let cache = FileManager.default.temporaryDirectory.appendingPathComponent("ladder-\(UUID().uuidString)")
        #expect(CoreAIModelLoad.unitEntry(.neuralEngine, assets: [], cacheRoot: cache) == .none)
    }

    struct EntryRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let entryInPlace: Bool
        let reads: Set<ModelComputeUnit>
        let unit: ModelComputeUnit
        let fallbackReason: String?
        let missing: [ModelComputeUnit]
    }

    @Test("inside a missing-capture scope the engine rung is tried only when its own load reads its compiled entry", arguments: [
        EntryRow(testDescription: "entry read by the engine load", entryInPlace: true, reads: [.neuralEngine, .gpu], unit: .neuralEngine,
                 fallbackReason: nil, missing: []),
        EntryRow(testDescription: "GPU-only entry", entryInPlace: true, reads: [.gpu], unit: .gpu,
                 fallbackReason: "neural-engine: compiled entry missing; compiling ahead", missing: [.neuralEngine]),
        EntryRow(testDescription: "no entry dir", entryInPlace: false, reads: [.neuralEngine, .gpu], unit: .cpu,
                 fallbackReason: "neural-engine: compiled entry missing; compiling ahead; gpu: compiled entry missing; compiling ahead",
                 missing: [.neuralEngine, .gpu]),
    ])
    func theEngineRungReadsItsEntry(_ row: EntryRow) async throws {
        let (url, cache) = try hashedAsset(entryInPlace: row.entryInPlace)
        defer { try? FileManager.default.removeItem(at: cache.deletingLastPathComponent()) }
        let placements = ModelPlacements(), units = UnitLog()
        let scoped = try await withEngineGuard(nil) {
            try await CoreAIModelLoad.$unitEntryReader.withValue({ _, unit in row.reads.contains(unit) }) {
                try await ModelCompileAhead.capturingMissing {
                    try await CoreAIModelLoad.load(url, name: "member", preferring: .neuralEngine, recordingIn: placements,
                                                   rule: .fallBack, gpuFirst: [], refusedInProcess: { false },
                                                   cacheRoot: cache) { options in units.append(options) }
                }
            }
        }
        #expect(units.count == 1 && scoped.missing == row.missing)
        #expect(placements.all() == [ModelPlacement(model: "member", requestedUnit: .neuralEngine, unit: row.unit,
                                                    fallbackReason: row.fallbackReason)])
    }

    struct PinnedEntryRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let unit: ModelComputeUnit
        let reads: Bool
        let outcome: ModelUnitCompile.Outcome
        let options: [SpecializationOptions]
    }

    @Test("compile ahead uses the pinned unit's compiled entry", arguments: [
        PinnedEntryRow(testDescription: "GPU entry missing", unit: .gpu, reads: false, outcome: .compiled,
                       options: [SpecializationOptions(preferredComputeUnitKind: .gpu)]),
        PinnedEntryRow(testDescription: "GPU entry in place", unit: .gpu, reads: true, outcome: .alreadyCompiled,
                       options: [SpecializationOptions(preferredComputeUnitKind: .gpu)]),
        PinnedEntryRow(testDescription: "CPU has nothing to compile", unit: .cpu, reads: false, outcome: .nothingToCompile,
                       options: []),
    ])
    func compileAheadUsesThePinnedUnitEntry(_ row: PinnedEntryRow) async throws {
        let (url, cache) = try hashedAsset(entryInPlace: true)
        defer { try? FileManager.default.removeItem(at: cache.deletingLastPathComponent()) }
        let options = Mutex<[SpecializationOptions]>([])
        let compiles = await withEngineGuard(nil) {
            await CoreAIModelLoad.$unitEntryReader.withValue({ _, unit in unit == row.unit && row.reads }) {
                await ModelCompileAhead.compileUnits(model: "member", units: [row.unit], announce: { _, _ in }) { _ in
                    try await CoreAIModelLoad.load(url, name: "member", preferring: .neuralEngine,
                                                   recordingIn: ModelPlacements(), rule: .fallBack, gpuFirst: [],
                                                   refusedInProcess: { false }, noteRefusal: {},
                                                   cacheRoot: cache) { option in
                        options.withLock { $0.append(option) }
                    }
                }
            }
        }
        #expect(compiles == [ModelUnitCompile(model: "member", unit: row.unit, outcome: row.outcome)])
        #expect(options.withLock { $0 } == row.options)
    }

    enum Scope: Sendable { case none, capturing, pinned }
    struct ClearRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let scope: Scope
        let kinds: [CoreAILoadErrorKind]
        let deleted: [String]
        let missing: [ModelComputeUnit]
        let value: String?
    }

    @Test("an engine rung's purge signature in a compile-ahead scope clears the asset's compiled entries", arguments: [
        ClearRow(testDescription: "purge in scope: cleared, noted, walks on", scope: .capturing, kinds: [.purge],
                 deleted: [], missing: [.neuralEngine, .gpu], value: "cpu"),
        ClearRow(testDescription: "refusal in scope: no clear", scope: .capturing, kinds: [.refusal],
                 deleted: [], missing: [], value: "gpu"),
        ClearRow(testDescription: "outside any scope: no clear", scope: .none, kinds: [.purge],
                 deleted: [], missing: [], value: "gpu"),
        ClearRow(testDescription: "pinned: cleared, not noted", scope: .pinned, kinds: [.purge],
                 deleted: [], missing: [], value: "neuralEngine"),
        ClearRow(testDescription: "other error in scope: no clear, nothing missing, walks on",
                 scope: .capturing, kinds: [.other], deleted: [], missing: [], value: "gpu"),
        ClearRow(testDescription: "not a model in scope: no clear, nothing missing, walks on",
                 scope: .capturing, kinds: [.notAModel], deleted: [], missing: [], value: "gpu"),
        ClearRow(testDescription: "other error pinned: no clear", scope: .pinned, kinds: [.other],
                 deleted: [], missing: [], value: nil),
    ])
    func anEngineFailureClearsTheEntry(_ row: ClearRow) async throws {
        for kind in row.kinds {
            let (url, cache) = try hashedAsset(entryInPlace: true)
            defer { try? FileManager.default.removeItem(at: cache.deletingLastPathComponent()) }
            let deletions = PurgeDeletions(), units = UnitLog(), load = {
                try? await CoreAIModelLoad.load(url, name: "member", preferring: .neuralEngine, recordingIn: ModelPlacements(),
                                                rule: .fallBack, gpuFirst: [], refusedInProcess: { false },
                                                cacheRoot: cache) { options -> String in
                    if units.append(options) == 1 { throw kind.error }
                    return options == .cpuOnly ? "cpu" : options == SpecializationOptions(preferredComputeUnitKind: .gpu) ? "gpu" : "neuralEngine"
                }
            }
            let scoped: (value: String?, missing: [ModelComputeUnit]) = await withEngineGuard(nil) {
                await CoreAIModelLoad.$compiledEntryDeleter.withValue({ url in deletions.names.withLock { $0.append(url.lastPathComponent) } }) {
                    await CoreAIModelLoad.$unitEntryReader.withValue({ _, _ in true }) {
                        switch row.scope {
                        case .none: (await load(), [])
                        case .capturing: await ModelCompileAhead.capturingMissing { await load() }
                        case .pinned:
                            await ModelCompileAhead.$pin.withValue(ModelCompileAhead.Pin(unit: .neuralEngine, announce: { _, _ in })) {
                                await ModelCompileAhead.capturingMissing { await load() }
                            }
                        }
                    }
                }
            }
            #expect(scoped.value == row.value && scoped.missing == row.missing && deletions.names.withLock { $0 } == row.deleted)
            #expect(FileManager.default.fileExists(atPath: cache.appendingPathComponent("25A1/mootai/\(hashedAssetHex)").path))
        }
    }
}
#endif
