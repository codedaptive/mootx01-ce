#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
@testable import ModelRuntimeKit
import Synchronization
import Testing
@testable import ModelRuntimeKitProviders

@Suite struct CoreAIModelLoadResidentPlacementTests {
    @Test("a load with no CPU exclusion and no engine or GPU entry is placed on the CPU and compiles once, CPU only")
    func residentLoadCompilesOnceOnCPU() async throws {
        let (url, cache) = try hashedAsset(entryInPlace: false)
        defer { try? FileManager.default.removeItem(at: cache.deletingLastPathComponent()) }
        let placements = ModelPlacements()
        let options = Mutex<[SpecializationOptions]>([])
        let value = try await CoreAIModelLoad.load(
            url, name: "resident base", preferring: .neuralEngine, recordingIn: placements,
            rule: .fallBack, gpuFirst: [], startUnit: nil, refusedInProcess: { false }, cacheRoot: cache
        ) { option -> String in
            options.withLock { $0.append(option) }
            return "loaded"
        }
        #expect(value == "loaded")
        #expect(options.withLock { $0 } == [.cpuOnly])
        #expect(placements.all() == [ModelPlacement(
            model: "resident base", requestedUnit: .neuralEngine, unit: .cpu,
            fallbackReason: "neural-engine: compiled entry missing; not compiled at use; gpu: compiled entry missing; not compiled at use")])
    }

    private struct GPUOpenFailed: Error, Equatable {}

    struct ResidentRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let entryInPlace: Bool
        let reads: Set<ModelComputeUnit>
        let options: [SpecializationOptions]
    }

    @Test("resident base excludes the CPU", arguments: [
        ResidentRow(testDescription: "engine and GPU entries missing: no rung with both reasons, nothing opened",
                    entryInPlace: false, reads: [], options: []),
        ResidentRow(testDescription: "engine missing, GPU in place and failing: the GPU's error, the CPU never opened",
                    entryInPlace: true, reads: [.gpu], options: [SpecializationOptions(preferredComputeUnitKind: .gpu)]),
    ])
    func residentBaseExcludesCPU(_ row: ResidentRow) async throws {
        let (url, cache) = try hashedAsset(entryInPlace: row.entryInPlace)
        defer { try? FileManager.default.removeItem(at: cache.deletingLastPathComponent()) }
        let placements = ModelPlacements()
        let options = Mutex<[SpecializationOptions]>([])
        func load() async throws -> String {
            try await withEngineGuard(nil) {
                try await CoreAIModelLoad.$unitEntryReader.withValue({ _, unit in row.reads.contains(unit) }) {
                    try await CoreAIResidentBase.openBase(
                        url, name: "resident base", preferring: .neuralEngine, recordingIn: placements,
                        rule: .fallBack, gpuFirst: [], startUnit: nil, refusedInProcess: { false }, cacheRoot: cache,
                        opening: { option in
                            options.withLock { $0.append(option) }
                            if row.entryInPlace { throw GPUOpenFailed() }
                            return "opened"
                        }, loading: { $0 })
                }
            }
        }
        if row.entryInPlace {
            await #expect(throws: GPUOpenFailed()) { try await load() }
        } else {
            await #expect(throws: ModelComputeLadder.NoRung(
                reason: "neural-engine: compiled entry missing; not compiled at use; gpu: compiled entry missing; not compiled at use")) {
                try await load()
            }
        }
        #expect(options.withLock { $0 } == row.options)
        #expect(placements.all().isEmpty)
    }

    struct CPUStart: Sendable {
        let preferred: ModelComputeUnit
        let startUnit: ModelComputeUnit?
    }

    @Test("a resident load with CPU preferred or set as the start unit tries no rung with or without capture",
          arguments: [CPUStart(preferred: .cpu, startUnit: nil), CPUStart(preferred: .neuralEngine, startUnit: .cpu)],
          [false, true])
    func residentBaseStartingOnCPU(_ row: CPUStart, capturingMissing: Bool) async throws {
        let (url, cache) = try hashedAsset(entryInPlace: false)
        defer { try? FileManager.default.removeItem(at: cache.deletingLastPathComponent()) }
        let placements = ModelPlacements()
        let options = Mutex<[SpecializationOptions]>([])
        func load() async throws -> String {
            try await withEngineGuard(nil) {
                try await CoreAIResidentBase.openBase(
                    url, name: "resident base", preferring: row.preferred, recordingIn: placements,
                    rule: .fallBack, gpuFirst: [], startUnit: row.startUnit, refusedInProcess: { false }, cacheRoot: cache,
                    opening: { option in
                        options.withLock { $0.append(option) }
                        return "opened"
                    }, loading: { $0 })
            }
        }
        await #expect(throws: ModelComputeLadder.NoRung(reason: "cpu: not tried for a resident base")) {
            if capturingMissing {
                _ = try await ModelCompileAhead.capturingMissing {
                    defer { #expect(ModelCompileAhead.missingCapture?.units == []) }
                    return try await load()
                }
            } else {
                _ = try await load()
            }
        }
        #expect(options.withLock { $0 } == [])
        #expect(placements.all().isEmpty)
    }
}
#endif
