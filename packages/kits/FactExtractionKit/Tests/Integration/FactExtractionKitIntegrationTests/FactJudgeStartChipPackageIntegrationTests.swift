import CryptoKit
import FactExtractionKit
@testable import FactExtractionKitProviders
import Foundation
import Testing
#if os(macOS) && canImport(CoreAI)
import CoreAI
import ModelRuntimeKit
import ModelRuntimeKitProviders

private final class JudgeLoadCalls: @unchecked Sendable {
    private let lock = NSLock()
    private var stored: [(ModelComputeUnit, String)] = []

    func record(_ unit: ModelComputeUnit, _ name: String) {
        lock.withLock { stored.append((unit, name)) }
    }

    var calls: [(ModelComputeUnit, String)] { lock.withLock { stored } }
}

private enum JudgeLoadStopped: Error { case standIn }
#endif

@Suite struct FactJudgeStartChipPackageIntegrationTests {
    private static let digest = "c4236ef2b29fcc514254f2f9c27210b20ab6f59720475dd5e1b7cc84f5d9c4bf"
    private static let tokenizer = #"""
    {"version":"1.0","truncation":null,"padding":null,
     "added_tokens":[
       {"id":0,"content":"[PAD]","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true},
       {"id":1,"content":"[CLS]","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true},
       {"id":2,"content":"[SEP]","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true},
       {"id":3,"content":"[UNK]","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true}],
     "normalizer":{"type":"Sequence","normalizers":[{"type":"Replace","pattern":{"Regex":"\\s{2,}|[\\n\\r\\t]"},"content":" "},{"type":"NFC"},{"type":"Strip","strip_left":false,"strip_right":true}]},
     "pre_tokenizer":{"type":"Metaspace","replacement":"▁","prepend_scheme":"always","split":true},
     "post_processor":{"type":"TemplateProcessing",
       "single":[{"SpecialToken":{"id":"[CLS]","type_id":0}},{"Sequence":{"id":"A","type_id":0}},{"SpecialToken":{"id":"[SEP]","type_id":0}}],
       "pair":[{"SpecialToken":{"id":"[CLS]","type_id":0}},{"Sequence":{"id":"A","type_id":0}},{"SpecialToken":{"id":"[SEP]","type_id":0}},{"Sequence":{"id":"B","type_id":1}},{"SpecialToken":{"id":"[SEP]","type_id":0}}],
       "special_tokens":{"[CLS]":{"id":"[CLS]","ids":[1],"tokens":["[CLS]"]},"[SEP]":{"id":"[SEP]","ids":[2],"tokens":["[SEP]"]}}},
     "decoder":{"type":"Metaspace","replacement":"▁","prepend_scheme":"always","split":true},
     "model":{"type":"Unigram","unk_id":3,"byte_fallback":false,"vocab":[["[PAD]",0.0],["[CLS]",0.0],["[SEP]",0.0],["[UNK]",0.0],["▁a",-1.0]]}}
    """#

    private static func hash(_ data: Data) -> String {
        SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
    }

    private static func package(version: Int, chip: String?, root: URL) throws -> FactJudgePackage {
        try FileManager.default.createDirectory(at: root.appendingPathComponent("model.aimodel"), withIntermediateDirectories: true)
        let model = Data("dummy".utf8)
        let tokenizerBytes = Data(tokenizer.utf8)
        try model.write(to: root.appendingPathComponent("model.aimodel/main.mlirb"))
        try tokenizerBytes.write(to: root.appendingPathComponent("tokenizer.json"))
        let modelHash = hash(model)
        var manifest: [String: Any] = [
            "schema_version": 2, "architecture": "cross-encoder-judge-v\(version)", "runtime": "coreai",
            "prompt_format": "cross-encoder-nli-chunkmax-v\(version)", "template_sha256": digest,
            "files": ["model": "model.aimodel", "tokenizer": "tokenizer.json"], "max_tokens": 512,
            "scores_columns": 3, "labels": 3, "support_index": 2, "rungs": [64, 128, 256, 512],
            "asset_sha256": hash(Data("main.mlirb\0\(modelHash)\n".utf8)),
            "files_sha256": ["model.aimodel/main.mlirb": modelHash, "tokenizer.json": hash(tokenizerBytes)]
        ]
        if let chip { manifest["start_chip"] = chip }
        try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent(FactJudgePackage.manifestName))
        return try FactJudgePackage(directory: root, templateSHA256: digest)
    }

    private static func result(version: Int, chip: String?) throws -> String {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        do {
            _ = try package(version: version, chip: chip, root: root)
            return "loaded"
        } catch FactExtractionError.invalidRequest(let reason) {
            return reason
        }
    }

    @Test func invalidChipIsRefusedBeforeFileVerification() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let manifest: [String: Any] = [
            "schema_version": 2, "architecture": "cross-encoder-judge-v1", "runtime": "coreai",
            "prompt_format": "cross-encoder-nli-chunkmax-v1", "template_sha256": Self.digest,
            "files": ["model": "model.aimodel", "tokenizer": "tokenizer.json"], "max_tokens": 512,
            "files_sha256": ["model.aimodel/main.mlirb": Self.digest, "tokenizer.json": Self.digest], "start_chip": "tpu"
        ]
        try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent(FactJudgePackage.manifestName))
        #expect(throws: FactExtractionError.invalidRequest("judge manifest start_chip must be gpu, neural_engine or cpu")) {
            _ = try FactJudgePackage(directory: root, templateSHA256: Self.digest)
        }
    }

    @Test(arguments: [1, 2]) func invalidChipIsRefused(version: Int) throws {
        #expect(try Self.result(version: version, chip: "tpu") == "judge manifest start_chip must be gpu, neural_engine or cpu")
    }

    @Test func stubIgnoresInvalidStartChip() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let table = Data(#"{"default_confidence": 0.5, "entries": []}"#.utf8)
        try table.write(to: root.appendingPathComponent("stub_judge_table.json"))
        // S-665: the stub loads no model and does not read start_chip.
        let manifest: [String: Any] = [
            "schema_version": 2, "architecture": "stub-judge-v1", "prompt_format": "judge-prompt-v1",
            "template_sha256": Self.digest, "start_chip": "tpu",
            "files_sha256": ["stub_judge_table.json": Self.hash(table)]
        ]
        try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent(FactJudgePackage.manifestName))
        #expect(throws: Never.self) {
            _ = try FactJudgePackage(directory: root, templateSHA256: Self.digest)
        }
    }

    @Test(arguments: [1, 2]) func gpuChipLoads(version: Int) throws {
        #if os(macOS) && canImport(CoreAI)
        #expect(try Self.result(version: version, chip: "gpu") == "loaded")
        #else
        #expect(try Self.result(version: version, chip: "gpu") == "this build has no Core AI runtime for a model judge")
        #endif
    }

    @Test(arguments: [1, 2]) func absentChipLoads(version: Int) throws {
        #if os(macOS) && canImport(CoreAI)
        #expect(try Self.result(version: version, chip: nil) == "loaded")
        #else
        #expect(try Self.result(version: version, chip: nil) == "this build has no Core AI runtime for a model judge")
        #endif
    }

    #if os(macOS) && canImport(CoreAI)
    private static let preferences: [(String?, ModelComputeUnit)] = [
        ("gpu", .gpu), ("neural_engine", .neuralEngine), ("cpu", .cpu), (nil, .neuralEngine)
    ]

    private func expectPackageLoad(version: Int, preference: (String?, ModelComputeUnit)) async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        let package = try Self.package(version: version, chip: preference.0, root: root)
        let verified = try #require(package.judge as? VerifiedFactJudge)
        let judge = try #require(verified.inner as? CrossEncoderJudge)
        let calls = JudgeLoadCalls()
        // The stand-in sees the scorer's requested unit before the GPU-first remap.
        try await CoreAIModelLoad.$modelStandIn.withValue({ _, unit, name in
            calls.record(unit, name)
            throw JudgeLoadStopped.standIn
        }) {
            _ = try? await judge.score(FactJudgeCandidate(template: "t", variant: nil, fields: [:]), spanText: "a")
        }
        let recorded = calls.calls
        #expect(recorded.count == 1)
        let call = try #require(recorded.first)
        #expect(call.0 == preference.1)
        #expect(call.1 == "cross-encoder judge")
    }

    @Test(arguments: preferences)
    func v1PackageLoadPrefersManifestChip(_ preference: (String?, ModelComputeUnit)) async throws {
        try await expectPackageLoad(version: 1, preference: preference)
    }

    @Test(arguments: preferences)
    func v2PackageLoadPrefersManifestChip(_ preference: (String?, ModelComputeUnit)) async throws {
        try await expectPackageLoad(version: 2, preference: preference)
    }
    #endif
}
