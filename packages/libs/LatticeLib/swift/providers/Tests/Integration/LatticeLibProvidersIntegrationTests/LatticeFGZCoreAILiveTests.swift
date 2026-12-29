#if os(macOS) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import ModelRuntimeKitTestSupport
import Testing
@testable import LatticeLibProviders

@Suite struct LatticeFGZCoreAILiveTests {
    private static let fgzAsset = URL(fileURLWithPath: ProcessInfo.processInfo.environment["MOOT_LATTICE_FGZ_COREAI_ASSET"]
        ?? "/Users/bob/devlop/ai-model-lab-runs/ane-forms/FGZ-instruct-edge-lattice-ne-c14-l1024-nelookup-mini/model.aimodel")
    private static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Tests/Conformance")

    private struct Prompts: Decodable {
        struct Case: Decodable { let name: String; let ids: [Int32] }
        let cases: [Case]
    }
    private struct Reference: Decodable {
        struct Case: Decodable {
            struct Logits: Decodable { let neural_engine: [Float]; let gpu: [Float] }
            let name: String; let labels: Int; let trimmed: Bool; let logits: Logits
        }
        let cases: [Case]
    }
    private static func load<T: Decodable>(_ name: String) throws -> T {
        try JSONDecoder().decode(T.self, from: Data(contentsOf: conformance.appendingPathComponent(name)))
    }
    private static func ids(_ prompt: Prompts.Case, trimmed: Bool) throws -> [Int32] {
        guard trimmed else { return prompt.ids }
        let markers = prompt.ids.indices.filter { prompt.ids[$0] == 50368 }
        let separator = try #require(prompt.ids.firstIndex(of: 50369))
        try #require(markers.count > 14)
        return Array(prompt.ids[..<markers[14]]) + Array(prompt.ids[separator...])
    }

    @Test(.enabled(if: FileManager.default.fileExists(atPath: fgzAsset.path),
                   "FGZ Core AI asset is absent; set MOOT_LATTICE_FGZ_COREAI_ASSET"),
          arguments: [ModelComputeUnit.neuralEngine, .gpu])
    func fgzMatchesReference(unit: ModelComputeUnit) async throws {
        let reference: Reference = try Self.load("gliclass_fgz_coreai_reference_v1.json")
        let prompts: Prompts = try Self.load("gliclass_prompt_ids_v1.json")
        #expect(reference.cases.count == 18)
        #expect(LatticeClassifierGraph.preferredUnit(for: LatticeClassifierGraph.fgzArchitecture) == .neuralEngine)
        let compiles = await ModelCompileAhead.compile(model: LatticeClassifierGraph.loadLabel, units: [unit],
                                                       announce: { _, _ in }) { pinned in
            _ = try await LatticeCoreAIModelLoad.onLadder(recordingIn: ModelPlacements())(
                Self.fgzAsset, pinned, LatticeClassifierGraph.loadLabel)
        }
        try #require(compiles.count == 1, "Compile results: \(compiles)")
        let compile = try #require(compiles.first)
        try #require(compile.unit == unit && (compile.outcome == .compiled || compile.outcome == .alreadyCompiled),
                     "Compile result: \(compile)")
        let placements = ModelPlacements()
        let scorer = try await CoreAILatticeWindowScorer(modelURL: Self.fgzAsset, shape: .pinned, unit: unit,
            load: LatticeCoreAIModelLoad.onLadder(recordingIn: placements))
        let placement = try #require(placements.all().first, "No placement for \(unit)")
        try #require(placement.unit == unit && placement.fallbackReason == nil, "Placement: \(placement)")
        var maximum: Float = 0
        var same = 0
        var total = 0
        var windows: [LatticeClassifierWindow] = []
        for item in reference.cases {
            let prompt = try #require(prompts.cases.first { $0.name == item.name })
            let ids = try Self.ids(prompt, trimmed: item.trimmed)
            let window = try LatticePrompt.window(ids, labelCount: item.labels)
            windows.append(window)
            let actual = try await scorer.logits(for: window)
            let expected = unit == .neuralEngine ? item.logits.neural_engine : item.logits.gpu
            #expect(actual.count == item.labels, "\(item.name): logit count")
            try #require(expected.count == item.labels)
            for (value, target) in zip(actual, expected) {
                let difference = abs(value - target)
                maximum = max(maximum, difference)
                let agrees = (value > 0) == (target > 0)
                #expect(agrees, "\(item.name): decision differs")
                same += agrees ? 1 : 0
                total += 1
            }
        }
        print("FGZ live \(unit.rawValue): cases \(reference.cases.count), max_abs_diff \(maximum), decisions same \(same)/\(total)")
        guard let hold = ReceiptHold.duration(from: ProcessInfo.processInfo.environment["MOOT_RECEIPT_HOLD_SECONDS"]) else { return }
        let clock = ContinuousClock()
        let end = clock.now.advanced(by: hold)
        while clock.now < end {
            for window in windows { _ = try await scorer.logits(for: window) }
        }
    }
}
#endif
