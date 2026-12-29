import CryptoKit
import Foundation
import Testing
import ContextDistillLib
import ModelRuntimeKit
import ModelRuntimeKitProviders

private struct RecipeBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        throw RuntimeFailure.inferenceFailed
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        RuntimeGeneration(bytes: Data("{\"scores\":[0.5,0.75,0.5]}".utf8),
                          stopReason: "token-scores", inputTokens: 3, outputTokens: 3)
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}

private struct RecipeFactory: ModelRuntimeBackendFactory {
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
        RecipeBackend()
    }
}

@Suite("LLMLingua recipe identity")
struct LLMLinguaRecipeIDTests {
    @Test("the token scorer reports the word mean v2 recipe")
    func scorerRecipeID() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        var vocab = (0..<105).map { "[unused\($0)]" }
        vocab[0] = "[PAD]"; vocab[100] = "[UNK]"; vocab[101] = "[CLS]"
        vocab[102] = "[SEP]"; vocab[103] = "[MASK]"; vocab[104] = "hello"
        let data = Data((vocab.joined(separator: "\n") + "\n").utf8)
        let url = directory.appendingPathComponent("tokenizer.txt")
        try data.write(to: url)
        let hash = SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
        let asset = ModelAsset(name: "tokenizer.txt", path: url.path, sha256: hash, bytes: Int64(data.count))
        let provisional = ModelPackageDescriptor(packageID: "", checkpointRevision: "test", assets: [asset],
            tokenizerHash: hash, architecture: "llmlingua2-mbert-coreai", precision: "fp32",
            backendABI: "test", adapterVersion: "1", supportedTaskKinds: ["token-scoring", "structured-generation"],
            languages: ["en"], inputLimit: 4096, outputLimit: 512,
            installedBytes: Int64(data.count), estimatedPeakBytes: 100)
        let descriptor = ModelPackageDescriptor(packageID: try provisional.derivedPackageID(),
            checkpointRevision: provisional.checkpointRevision, assets: provisional.assets,
            tokenizerHash: provisional.tokenizerHash, architecture: provisional.architecture,
            precision: provisional.precision, backendABI: provisional.backendABI,
            adapterVersion: provisional.adapterVersion, supportedTaskKinds: provisional.supportedTaskKinds,
            languages: provisional.languages, inputLimit: provisional.inputLimit, outputLimit: provisional.outputLimit,
            installedBytes: provisional.installedBytes, estimatedPeakBytes: provisional.estimatedPeakBytes)
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .inline, factory: RecipeFactory())
        let scorer = try LLMLinguaRuntimeTokenScorer(manager: manager, descriptor: descriptor,
                                                       vocabularyURL: url, ownerID: "test")
        let result = try await scorer.score(TokenScoreRequest(blockID: "test", text: "hello",
                                                               protectedSpans: [], deadline: Date().addingTimeInterval(10)))
        #expect(result.scores.count == 1)
        #expect(result.recipeID == "llmlingua2-word-mean-v2")
    }
}
