import Foundation
import Testing
import CorpusKit
import ModelRuntimeKit
import ModelRuntimeKitProviders
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension EngineLoadPolicyTests {
    struct MissingEntryRow: Sendable, CustomTestStringConvertible {
        let name: String
        let gpuEntryPresent: Bool
        let attempts: [ComputePlacement.Unit]
        let missing: [ModelComputeUnit]?
        let placement: ComputePlacement
        var testDescription: String { name }
    }

    static let missingEntryRows: [MissingEntryRow] = [
        MissingEntryRow(
            name: "no entry directory", gpuEntryPresent: false, attempts: [.cpu], missing: [.neuralEngine, .gpu],
            placement: .fallback(.cpu, reason:
                "neural-engine: compiled entry missing; compiling ahead; gpu: compiled entry missing; compiling ahead")),
        MissingEntryRow(
            name: "GPU entry present", gpuEntryPresent: true, attempts: [.gpu], missing: [.neuralEngine],
            placement: .fallback(.gpu, reason: "neural-engine: compiled entry missing; compiling ahead")),
        MissingEntryRow(
            name: "GPU entry present, outside a capture", gpuEntryPresent: true, attempts: [.gpu],
            missing: nil,
            placement: .fallback(.gpu, reason: "neural-engine: compiled entry missing; not compiled at use")),
    ]

    @Test("a missing compiled entry is skipped, never compiled in the request; inside a capture it is compiled ahead",
          arguments: missingEntryRows)
    func missingEntryIsCompiledAhead(_ row: MissingEntryRow) async throws {
        let log = AttemptLog()
        let url = try asset(hashed: true)
        let policy = policy()
        if row.gpuEntryPresent { try makeEntryDirectory(for: url, under: policy.cacheRoot) }
        let loadOnce = {
            try await policy.load([url], modelID: "m", requesting: .neuralEngine) { unit in
                await log.record(unit)
                return unit
            }
        }
        let load = { () async throws -> (value: (ComputePlacement.Unit, ComputePlacement), missing: [ModelComputeUnit]?) in
            guard row.missing != nil else { return (try await loadOnce(), nil) }
            return try await ModelCompileAhead.capturingMissing { try await loadOnce() }
        }
        let (loaded, missing) = row.gpuEntryPresent
            ? try await CoreAIModelLoad.$unitEntryReader.withValue({ _, unit in unit == .gpu }) { try await load() }
            : try await load()
        #expect(await log.attempts == row.attempts)
        if let expected = row.missing { #expect(missing == expected) }
        #expect(loaded.0 == row.attempts.last)
        #expect(loaded.1 == row.placement)
    }
}
