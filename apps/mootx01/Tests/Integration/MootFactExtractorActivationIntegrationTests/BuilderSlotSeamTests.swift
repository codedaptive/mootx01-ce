#if os(macOS) && canImport(CoreAI)
import ContextDistillLib
import FactExtractionKit
import Foundation
import Testing
@testable import MootFactExtractorActivation

@Suite("builder child slot routing")
struct BuilderSlotSeamTests {
    /// The fp16 recall scorer loads through the child in the supplied slot.
    /// The budget tokenizer pins the canonical cl100k ranks by SHA-256, so the fixture is the real file.
    @Test
    func recallUsesSuppliedSlot() async throws {
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let models = layout.root.appendingPathComponent("models")
        let tokenizer = models.appendingPathComponent("tokenizer.json")
        try Data(#"{"model":{"type":"WordPiece","vocab":{"[UNK]":100,"[CLS]":101,"[SEP]":102,"hello":104}}}"#.utf8)
            .write(to: tokenizer)
        let config = layout.root.appendingPathComponent("config.json")
        var settings = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: config)) as? [String: Any])
        let budget = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("Fixtures/cl100k_base.tiktoken")
        let budgetCopy = models.appendingPathComponent("cl100k_base.tiktoken")
        try Data(contentsOf: budget).write(to: budgetCopy)
        settings["recall_compression"] = ["enabled": true, "model": "mbert", "precision": "fp16", "version": "v1",
            "coreai_asset": models.appendingPathComponent("mbert-ne-fp16.aimodel").path,
            "tokenizer_json": tokenizer.path, "budget_tokenizer": budgetCopy.path]
        try JSONSerialization.data(withJSONObject: settings).write(to: config)
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let scorer = try #require(RecallCompressionBuilder.build(settingsDirectory: layout.root, executableURL: layout.binary,
            physicalMemoryBytes: ProcessInfo.processInfo.physicalMemory, mootai: slot))
        try #require(try await scorer.countBudgetTokens("hello") == 1)
        await #expect(throws: (any Error).self) {
            _ = try await scorer.score(TokenScoreRequest(blockID: "one", text: "hello", protectedSpans: [],
                deadline: Date().addingTimeInterval(30)))
        }
        #expect(FileManager.default.fileExists(atPath: layout.binary.deletingLastPathComponent()
            .appendingPathComponent("mootai.launches").path))
    }

    /// The NuExtract extractor loads through the child in the supplied slot.
    @Test
    func factExtractorUsesSuppliedSlot() async throws {
        let layout = try DreamRefusalFixture.layout()
        defer { try? FileManager.default.removeItem(at: layout.root) }
        let slot = ProcessModelRuntime.MootAIChildSlot()
        let extractor = try #require(FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract,
            settingsDirectory: layout.root, preferences: .unset, executableURL: layout.binary, mootai: slot))
        await #expect(throws: (any Error).self) {
            _ = try await extractor.extract(FactExtractionRequest(sourceID: "source", sourceDigest: "digest",
                sourceText: "hello", eligibleSourceSpans: [], maximumFacts: 4))
        }
        #expect(FileManager.default.fileExists(atPath: layout.binary.deletingLastPathComponent()
            .appendingPathComponent("mootai.launches").path))
    }
}
#endif
