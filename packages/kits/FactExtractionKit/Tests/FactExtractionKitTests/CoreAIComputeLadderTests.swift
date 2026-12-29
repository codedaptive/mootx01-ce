import CorpusKit
import FactExtractionKit
import Testing

/// The compute-unit spellings round-trip in declared order.
@Test func theLadderOrderAndSpelling() {
    #expect(FactComputeUnit.allCases.map(\.rawValue) == ["neural-engine", "gpu", "cpu"])
    #expect(FactComputeUnit(rawValue: "neural_engine") == nil)
    for unit in FactComputeUnit.allCases {
        #expect(FactComputeUnit(rawValue: unit.rawValue) == unit)
    }
}

/// Fact-chain and encoder units match in order and spelling so a status reader sees one vocabulary.
/// Rust twin: `the_fact_chain_unit_spelling_is_the_encoders` in
/// `packages/kits/AriaMcpKit/rust/tests/aria_v2_estate_diagnostics_tests.rs` (FEK's Rust crate does not depend on
/// corpus-kit).
@Test func theFactChainUnitSpellingIsTheEncoders() {
    #expect(FactComputeUnit.allCases.map(\.rawValue) == ComputePlacement.Unit.allCases.map(\.rawValue))
}

#if os(macOS) && canImport(CoreAI)
import CoreAI
import CorpusKitProviders
import FactExtractionKit
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Testing
@testable import FactExtractionKitProviders

/// The compute ladder: every model has a GPU fallback. Every fact-chain load
/// starts at its preferred unit and moves down, neural-engine, gpu, cpu,
/// recording why. Driven by scripted rungs and the engine guard's scripted
/// log reader; no real model is loaded.
/// Rust twin: the providers' `compute_ladder_tests`, for the GPU and CPU walk and the placement record (the
/// ladder is ModelRuntimeKit's). The engine-refusal tests have none: the
/// Rust port has no Neural Engine rung (FACTEXTRACTIONKIT_SPEC § The compute ladder).
private let refusedCompile = ["MPSGraphExecutable.mm:5429: Full compile with ANE as preferred device failed. Falling back to full compile on GPU."]

@Test("an engine-refused compile loads on the GPU, with the fallback recorded")
func anEngineRefusalLoadsOnTheGPU() async throws {
    let url = try asset()
    defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
    let reads = Reads(), placements = ModelPlacements()
    var calls = 0
    CoreAIModelLoad.engineGuard = CorpusEngineCompileGuard()
    let value = try await CoreAIEngineGuard.$logReader.withValue(reads.reader(refusedCompile)) {
        try await CoreAIModelLoad.load(url, name: "gliclass finder member age", preferring: .neuralEngine,
                                       recordingIn: placements) { _ in
            calls += 1
            // Core AI compiled the engine request for the GPU without an error; the guard discards it.
            return calls == 1 ? "a GPU program under the engine's label" : "the GPU rung's program"
        }
    }
    #expect(value == "the GPU rung's program")
    // The guard read the log for the engine rung only; the GPU rung asks for no engine.
    #expect(reads.count == 1)
    let placement = try #require(placements.all().first)
    #expect(placement.requestedUnit == .neuralEngine && placement.unit == .gpu && placement.fellBack)
    #expect(placement.fallbackReason?.hasPrefix("neural-engine: the Neural Engine refused the compile of model.aimodel") == true)
    // The log line is the placement's description.
    #expect(placement.description.hasPrefix("gliclass finder member age: requested neural-engine, loaded on gpu (fallback: neural-engine: "))
}

@Test("an engine resource error thrown by Core AI (Code=54) loads on the GPU")
func aThrownEngineRefusalLoadsOnTheGPU() async throws {
    let url = try asset()
    defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
    let placements = ModelPlacements()
    var calls = 0
    CoreAIModelLoad.engineGuard = CorpusEngineCompileGuard()
    let value = try await CoreAIEngineGuard.$logReader.withValue(Reads().reader([])) {
        try await CoreAIModelLoad.load(url, name: "arctic finder member age", preferring: .neuralEngine,
                                       recordingIn: placements) { _ -> String in
            calls += 1
            if calls == 1 {
                throw NSError(domain: "com.apple.CoreAI", code: 54,
                              userInfo: [NSLocalizedDescriptionKey: "Program load failed — no ANE resources (transient; retry)"])
            }
            return "the GPU rung's program"
        }
    }
    #expect(value == "the GPU rung's program")
    #expect(placements.all() == [ModelPlacement(model: "arctic finder member age", requestedUnit: .neuralEngine,
        unit: .gpu, fallbackReason: "neural-engine: " + ModelComputeLadder.reason(NSError(domain: "com.apple.CoreAI", code: 54,
            userInfo: [NSLocalizedDescriptionKey: "Program load failed — no ANE resources (transient; retry)"])))])
}

@Test("a GPU-preferred model (NuExtract) never tries the engine")
func aGPUPreferredModelNeverTriesTheEngine() async throws {
    // Through the shared load: the engine guard, which only the engine rung runs under, never reads the log.
    let url = try asset()
    defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
    let reads = Reads(), placements = ModelPlacements()
    CoreAIModelLoad.engineGuard = CorpusEngineCompileGuard()
    let value = try await CoreAIEngineGuard.$logReader.withValue(reads.reader(refusedCompile)) {
        try await CoreAIModelLoad.load(url, name: "bonsai base", preferring: .gpu, recordingIn: placements) { _ in "gpu" }
    }
    #expect(value == "gpu" && reads.count == 0)
    #expect(placements.all() == [ModelPlacement(model: "bonsai base", requestedUnit: .gpu, unit: .gpu, fallbackReason: nil)])
    // NuExtract's configuration defaults to the GPU, and its worker child is told so.
    let configuration = try CoreAINuExtractWorkerConfiguration(assetURL: url, tokenizerURL: url, modelVersion: "v", prefillTokens: 8)
    #expect(configuration.preferredUnit == .gpu)
    #expect(!configuration.executionIdentity.contains("\"unit\""))
}

@Test("extractor_unit=neural_engine asks the engine first")
func theExtractorUnitAsksTheEngineFirst() async throws {
    let url = try asset()
    defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
    let configuration = try CoreAINuExtractWorkerConfiguration(assetURL: url, tokenizerURL: url, modelVersion: "v",
                                                               prefillTokens: 8, preferredUnit: .neuralEngine)
    #expect(configuration.preferredUnit == .neuralEngine)
    #expect(configuration.executionIdentity.contains("\"unit\":\"neural-engine\""))
    // The Tiny engine's own load path: the engine rung runs first (the guard reads the log once), then the
    // GPU and CPU rungs; the asset is not a model, so every rung fails and the CPU's error is thrown.
    let tokenizer = url.deletingLastPathComponent().appendingPathComponent("tokenizer.json")
    try Data(#"{"model":{"vocab":{"a":0},"merges":[]}}"#.utf8).write(to: tokenizer)
    let reads = Reads()
    CoreAIModelLoad.engineGuard = CorpusEngineCompileGuard()
    await #expect(throws: (any Error).self) {
        try await CoreAIEngineGuard.$logReader.withValue(reads.reader([])) {
            _ = try await CoreAINuExtractEngine(assetURL: url, tokenizerURL: tokenizer, maximumNewTokens: 8,
                                                prefillTokens: 64, preferredUnit: configuration.preferredUnit)
        }
    }
    #expect(reads.count == 1)
}

#endif
