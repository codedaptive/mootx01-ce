#if os(macOS) && canImport(CoreAI)
import ContextDistillLib
import Foundation
import Testing
@testable import MootFactExtractorActivation

/// Scratch settings fail validation before installing a child or using the runtime manager.
@Suite("Native recall compression activation")
struct RecallCompressionBuilderTests {
    static func noMootAI(_ directory: URL) -> URL { directory.appendingPathComponent("bin/mootx01") }

    @Test("Automatic RAM policy does not relabel assets or override explicit preferences")
    func automaticPolicy() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let path = directory.appendingPathComponent("config.json")
        let gib: UInt64 = 1_024 * 1_024 * 1_024
        try Data(#"{"recall_compression":{"enabled":true}}"#.utf8).write(to: path)
        #expect(RecallCompressionBuilder.build(settingsDirectory: directory, executableURL: Self.noMootAI(directory),
                physicalMemoryBytes: 16 * gib) == nil)
        for (ram, selected) in [(UInt64(24), "mbert"), (128, "xlmr")] {
            let scorer = try #require(RecallCompressionBuilder.build(settingsDirectory: directory, executableURL: Self.noMootAI(directory),
                physicalMemoryBytes: ram * gib))
            do {
                _ = try await scorer.countBudgetTokens("A memory.")
                Issue.record("An absent selected profile must not load another model")
            } catch { #expect(String(describing: error).contains("automatic \(selected) profile is not installed")) }
        }
        try Data(#"{"recall_compression":{"enabled":true,"model":"mbert"}}"#.utf8).write(to: path)
        #expect(RecallCompressionBuilder.build(settingsDirectory: directory, executableURL: Self.noMootAI(directory),
                physicalMemoryBytes: 8 * gib) != nil)
        try Data(#"{"recall_compression":{"enabled":true,"model":"mootdd"}}"#.utf8).write(to: path)
        #expect(RecallCompressionBuilder.build(settingsDirectory: directory, executableURL: Self.noMootAI(directory),
                physicalMemoryBytes: 128 * gib) == nil)
    }

    @Test("Disabled is absent; requested-on invalid package preserves fallback reason")
    func requestedState() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let path = directory.appendingPathComponent("config.json")
        try Data(#"{"recall_compression":{"enabled":false}}"#.utf8).write(to: path)
        #expect(RecallCompressionBuilder.build(settingsDirectory: directory, executableURL: Self.noMootAI(directory)) == nil)
        try Data(#"{"recall_compression":{"enabled":true,"model":"mbert"}}"#.utf8).write(to: path)
        let scorer = try #require(RecallCompressionBuilder.build(settingsDirectory: directory, executableURL: Self.noMootAI(directory)))
        do {
            _ = try await scorer.countBudgetTokens("A memory.")
            Issue.record("Invalid installed package must not become a usable scorer")
        } catch {
            #expect(String(describing: error).contains("package settings"))
        }
    }

    @Test("Precision admits the w8a16 GPU and fp16 Neural Engine packages only")
    func precisionGate() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let path = directory.appendingPathComponent("config.json")
        // Absolute paths that do not exist: an admitted precision reaches package
        // activation and fails there; a refused one stops at the settings check.
        let missing = directory.appendingPathComponent("absent").path
        for (precision, admitted) in [("w8a16", true), ("fp16", true), ("bf16", false), ("fp32", false)] {
            let settings: [String: Any] = ["recall_compression": ["enabled": true, "model": "mbert",
                "precision": precision, "version": "test", "coreai_asset": missing,
                "tokenizer_json": missing, "budget_tokenizer": missing]]
            try JSONSerialization.data(withJSONObject: settings).write(to: path)
            let scorer = try #require(RecallCompressionBuilder.build(settingsDirectory: directory, executableURL: Self.noMootAI(directory)))
            do {
                _ = try await scorer.countBudgetTokens("A memory.")
                Issue.record("Missing package files must not become a usable scorer")
            } catch {
                let reason = String(describing: error)
                #expect(reason.contains("package activation failed") == admitted, "\(precision): \(reason)")
                #expect(reason.contains("precision w8a16 or fp16") == !admitted, "\(precision): \(reason)")
            }
        }
    }

    @Test(arguments: [("w8a16", true), ("w8a16", false), ("fp16", true), ("fp16", false)])
    func packageBuildWithoutMootAIBuildsNothing(precision: String, inProcessOnly: Bool) throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let settings: [String: Any] = ["recall_compression": ["enabled": true, "model": "mbert",
            "precision": precision, "version": "test", "coreai_asset": "/absent/model.aimodel",
            "tokenizer_json": "/absent/tokenizer.json", "budget_tokenizer": "/absent/budget.tiktoken"]]
        try JSONSerialization.data(withJSONObject: settings).write(to: directory.appendingPathComponent("config.json"))
        #expect(RecallCompressionBuilder.build(settingsDirectory: directory,
            executableURL: inProcessOnly ? Self.noMootAI(directory) : nil, physicalMemoryBytes: 0,
            mootai: ProcessModelRuntime.MootAIChildSlot(), inProcessOnly: inProcessOnly) == nil)
    }
}
#endif
