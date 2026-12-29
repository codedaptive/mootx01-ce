import CryptoKit
import FactExtractionKit
import Foundation
import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

@Suite("Package verification around a load")
struct PackageVerificationTests {
    /// Records each check and each scoring call, in order.
    private final class Switch: @unchecked Sendable {
        var events: [String] = []
    }

    private struct ScoringJudge: LocalScoringJudge {
        let log: Switch
        func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double {
            log.events.append("judge"); return 0.7
        }
    }

    @Test("A model judge's files are verified once, before the call that compiles its model; a difference fails it for good")
    func verifiedJudge() async throws {
        let candidate = FactJudgeCandidate(template: "t", variant: nil, fields: [:])
        let passing = Switch()
        let judge = VerifiedFactJudge(ScoringJudge(log: passing)) { passing.events.append("verify") }
        #expect(try await judge.judge(candidate, spanText: "s", source: .localOnly) == .local(confidence: 0.7))
        #expect(try await judge.judge(candidate, spanText: "s", source: .localOnly) == .local(confidence: 0.7))
        #expect(passing.events == ["verify", "judge", "judge"], "verified once, before the call that loads the model")

        let failing = Switch()
        let changed = VerifiedFactJudge(ScoringJudge(log: failing)) {
            failing.events.append("verify"); throw FactExtractionError.invalidRequest("x")
        }
        for _ in 0..<2 {
            await #expect(throws: FactExtractionError.invalidRequest("judge package files changed before the model loaded")) {
                _ = try await changed.judge(candidate, spanText: "s", source: .localOnly)
            }
        }
        #expect(failing.events == ["verify"], "a refused judge never loads its model and is not verified again")
    }

    /// A Tiny stand-in that "launches" a mootai child on demand and answers every
    /// prompt with `{}`.
    private actor CountingExtractor: FactExtractor, NativeFactPromptGenerator, RuntimeLoadCounting {
        nonisolated let spec = FactExtractorModelSpec(providerID: "p", modelID: "m", modelVersion: "v", schemaVersion: "s",
            extractorKind: .specializedModel, maximumInputCharacters: 100, maximumFactsPerSource: 1)
        var launches: UInt64 = 0
        var running = false
        func extract(_ request: FactExtractionRequest) async throws -> FactExtractionResponse {
            throw FactExtractionError.unavailable("unused")
        }
        func generatePrompt(_ prompt: String, budget: FactWorkBudget) async throws -> String {
            if !running { running = true; launches += 1 }
            return "{}"
        }
        func loadGeneration() -> UInt64 { launches }
        func stop() { running = false }
    }

    private func fixture(packageID: String? = nil) async throws ->
        (root: URL, weights: URL, extractor: CountingExtractor, backend: any ModelRuntimeBackend,
         generate: () async throws -> RuntimeGeneration) {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("launch-verify-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        let weights = root.appendingPathComponent("weights.bin")
        try Data("weights".utf8).write(to: weights)
        let asset = ModelAsset(name: "model/weights.bin", path: weights.path,
            sha256: SHA256.hash(data: Data("weights".utf8)).map { String(format: "%02x", $0) }.joined(), bytes: 7)
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: "r", assets: [asset], tokenizerHash: "",
            architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v", supportedTaskKinds: ["structured-generation"],
            languages: ["en"], inputLimit: 64, outputLimit: 64, installedBytes: 7, estimatedPeakBytes: 7)
        let descriptor = ModelPackageDescriptor(packageID: try packageID ?? draft.derivedPackageID(), checkpointRevision: "r",
            assets: [asset], tokenizerHash: "", architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v",
            supportedTaskKinds: ["structured-generation"], languages: ["en"], inputLimit: 64, outputLimit: 64,
            installedBytes: 7, estimatedPeakBytes: 7)
        let extractor = CountingExtractor()
        let factory = NuExtractRuntimeBackendFactory(makeExtractor: { _ in extractor },
            unload: { extractor in await (extractor as? CountingExtractor)?.stop() },
            observedMemory: { _, now in RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now) })
        let backend = try await factory.load(descriptor: descriptor)
        let prompt = try JSONSerialization.data(withJSONObject: ["prompt": "p",
            "budget": ["maximumInputTokens": 64, "maximumChunks": 1, "maximumFacts": 1]])
        func generate() async throws -> RuntimeGeneration {
            try await backend.generate(StructuredGenerationRequest(requestID: UUID(), renderedInput: prompt,
                maximumOutputTokens: 64, deadline: Date(timeIntervalSinceNow: 60)))
        }
        return (root, weights, extractor, backend, generate)
    }

    /// Rust twin: `a_file_changed_before_a_new_mootai_launch_fails_that_generation_and_every_later_one`.
    @Test("A file changed before a new mootai launch fails that generation and every later one")
    func aFileChangedBeforeANewMootAILaunchFailsThatGenerationAndEveryLaterOne() async throws {
        let (root, weights, _, backend, generate) = try await fixture()
        defer { try? FileManager.default.removeItem(at: root) }
        _ = try await generate()
        // The same mootai child keeps running: no second check while it lives.
        try Data("weighTs".utf8).write(to: weights)
        _ = try await generate()
        // A new mootai child reads the changed file: refused, then refused for good.
        await backend.unload()
        await #expect(throws: RuntimeFailure.assetMismatch) { _ = try await generate() }
        try Data("weights".utf8).write(to: weights)
        await #expect(throws: RuntimeFailure.assetMismatch) { _ = try await generate() }
    }

    /// Rust twin: `an_invalid_identity_after_a_mootai_launch_is_refused_as_unsupported_package`.
    @Test("An invalid identity found after a mootai launch is refused as unsupportedPackage, then for good")
    func anInvalidIdentityAfterAMootAILaunchIsRefusedAsUnsupportedPackage() async throws {
        let (root, _, extractor, _, generate) = try await fixture(packageID: "wrong")
        defer { try? FileManager.default.removeItem(at: root) }
        await #expect(throws: RuntimeFailure.unsupportedPackage) { _ = try await generate() }
        #expect(await extractor.launches == 1)
        await #expect(throws: RuntimeFailure.unsupportedPackage) { _ = try await generate() }
        #expect(await extractor.launches == 1)
    }
}
