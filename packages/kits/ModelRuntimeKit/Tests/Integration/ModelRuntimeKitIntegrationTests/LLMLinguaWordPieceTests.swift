import Foundation
import Testing
import ContextDistillLib
import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

struct LLMLinguaWordPieceTests {
    private func tokenizer() throws -> LLMLinguaWordPiece {
        var vocab = (0..<110).map { "[unused\($0)]" }
        vocab[0] = "[PAD]"; vocab[100] = "[UNK]"; vocab[101] = "[CLS]"; vocab[102] = "[SEP]"
        vocab[103] = "[MASK]"; vocab[104] = "hello"; vocab[105] = "世"; vocab[106] = "界"
        vocab[107] = "$"; vocab[108] = "ab"; vocab[109] = "##cd"
        let url = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try (vocab.joined(separator: "\n") + "\n").write(to: url, atomically: true, encoding: .utf8)
        defer { try? FileManager.default.removeItem(at: url) }
        return try LLMLinguaWordPiece(vocabularyURL: url)
    }
    @Test func scoreWindowsCoverEveryTokenOnce() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        var vocab: [String] = (0..<106).map { (index: Int) -> String in "[unused\(index)]" }
        vocab[100] = "[UNK]"; vocab[101] = "[CLS]"; vocab[102] = "[SEP]"
        vocab[104] = "word"; vocab[105] = "."
        let vocabulary = directory.appendingPathComponent("vocab.txt")
        try vocab.joined(separator: "\n").write(to: vocabulary, atomically: true, encoding: .utf8)
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: "r", assets: [], tokenizerHash: "",
            architecture: "llmlingua2-mbert-coreai", precision: "fp32", backendABI: "test", adapterVersion: "1",
            supportedTaskKinds: ["token-scoring", "structured-generation"], languages: ["en"], inputLimit: 4096, outputLimit: 512,
            installedBytes: 0, estimatedPeakBytes: 1)
        let descriptor = ModelPackageDescriptor(packageID: try draft.derivedPackageID(), checkpointRevision: "r", assets: [],
            tokenizerHash: "", architecture: "llmlingua2-mbert-coreai", precision: "fp32", backendABI: "test", adapterVersion: "1",
            supportedTaskKinds: ["token-scoring", "structured-generation"], languages: ["en"], inputLimit: 4096, outputLimit: 512,
            installedBytes: 0, estimatedPeakBytes: 1)
        let backend = WindowRecordingBackend()
        let manager = ModelRuntimeManager(limitBytes: 1_000, hostPolicy: .inline, factory: WindowFactory(backend: backend))
        let scorer = try LLMLinguaRuntimeTokenScorer(manager: manager, descriptor: descriptor, vocabularyURL: vocabulary, ownerID: "test")
        let text = String(repeating: "word ", count: 499) + ". " + String(repeating: "word ", count: 512)
        let result = try await scorer.score(TokenScoreRequest(blockID: "sentence", text: text, protectedSpans: [],
            deadline: Date(timeIntervalSinceNow: 60)))
        let windows: [[Int]] = await backend.takeWindows()
        let windowCounts: [Int] = windows.map(\.count)
        #expect(windowCounts == [502, 512, 3])
        let firstWindow: [Int]? = windows.first
        let lastWindow: [Int]? = windows.last
        #expect(firstWindow?.first == 101 && firstWindow?.last == 102)
        #expect(windows.allSatisfy { (window: [Int]) -> Bool in window.first == 101 })
        #expect(lastWindow?.last == 102)
        let content: [Int] = windows.flatMap { (window: [Int]) -> [Int] in Array(window.dropFirst().filter { (id: Int) -> Bool in id != 102 }) }
        let expectedContent: [Int] = Array(repeating: 104, count: 499) + [105] + Array(repeating: 104, count: 512)
        #expect(content == expectedContent)
        let scoreCount: Int = result.scores.count
        #expect(scoreCount == 1012)
        let full = String(repeating: "word ", count: 1022)
        let fullResult = try await scorer.score(TokenScoreRequest(blockID: "full", text: full, protectedSpans: [],
            deadline: Date(timeIntervalSinceNow: 60)))
        let fullWindows: [[Int]] = await backend.takeWindows()
        let fullWindow: [Int] = [101] + Array(repeating: 104, count: 511)
        let expectedFullWindows: [[Int]] = Array(repeating: fullWindow, count: 2)
        #expect(fullWindows == expectedFullWindows)
        let fullScoreCount: Int = fullResult.scores.count
        #expect(fullScoreCount == 1022)
    }

    @Test func testCJKAndASCIISymbolBoundaries() throws {
        let result = try tokenizer().encodeDetailed("hello世界$abcd")
        #expect(result.ids == [101,104,105,106,107,108,109,102])
        #expect(result.tokens == ["hello","世","界","$","ab","##cd"])
        #expect(result.spans[2].startUTF8Byte == 8)
        #expect(result.spans[2].endUTF8Byte == 11)
    }
    @Test func testCleanTextRetainsOriginalCoordinates() throws {
        let result = try tokenizer().encodeDetailed("ab\u{0000}cd")
        #expect(result.ids == [101,108,109,102])
        #expect(result.spans[1].startScalar == 3)
        #expect(result.spans[1].endScalar == 5)
    }
    @Test func testFullLongInputAndUnknownLongWord() throws {
        let tokenizer = try tokenizer()
        #expect(try tokenizer.encode(String(repeating: "hello ", count: 1500)).ids.count == 1502)
        #expect(try tokenizer.encode(String(repeating: "a", count: 101)).ids == [101,100,102])
    }
    @Test func testSpecialTokensRemainOneToken() throws {
        #expect(try tokenizer().encode("hello[MASK]hello").ids == [101,104,103,104,102])
    }
}

private struct WindowFactory: ModelRuntimeBackendFactory {
    let backend: WindowRecordingBackend
    func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend { backend }
}

private actor WindowRecordingBackend: ModelRuntimeBackend {
    private var windows: [[Int]] = []
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification { throw RuntimeFailure.unsupportedPackage }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        let body = try #require(JSONSerialization.jsonObject(with: request.renderedInput) as? [String: Any])
        let ids = try #require(body["ids"] as? [Int])
        windows.append(ids)
        let bytes = try JSONSerialization.data(withJSONObject: ["scores": Array(repeating: 0.5, count: ids.count)])
        return RuntimeGeneration(bytes: bytes, stopReason: "token-scores", inputTokens: ids.count, outputTokens: ids.count)
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
    func takeWindows() -> [[Int]] { defer { windows = [] }; return windows }
}
