import CryptoKit
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import Testing

/// The cross-encoder judge tests that read the committed fixtures in
/// `Tests/Conformance` (`cross_encoder_judge_v1.json`, the vendored
/// `cross_encoder_tokenizer_v1.json` and `cross_encoder_tokenizer_edges_v1.json`)
/// or write real package directories and load them through
/// `FactJudgePackage`: the fixture pins, the manifest and tokenizer refusals,
/// the claim renderer, tokenizer, chunking and pair ids against the vectors, and
/// the judge over a fake scorer. They read and write real files, so they are
/// integration tests (rule 11). Rust:
/// `rust-providers/tests/integration/cross_encoder_judge_integration.rs`.
/// The helpers are copies of the unit suite's
/// (`Tests/FactExtractionKitTests/CrossEncoderJudgeTests.swift`), of
/// `FactJudgment.localConfidence`: a test target cannot share another's source.
/// Only the claim-to-candidate helper, `JudgeClaim.candidate`, is shared, through
/// the `FactExtractionKitTestSupport` target.
@Suite struct CrossEncoderJudgeIntegrationTests {
    /// `Tests/Conformance`, three path components up from this file.
    static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().appendingPathComponent("Conformance")
    static let digest = "c4236ef2b29fcc514254f2f9c27210b20ab6f59720475dd5e1b7cc84f5d9c4bf"

    struct Vectors: Decodable {
        struct Chunk: Decodable {
            let text: String
            let inputIDs: [Int32]
            enum CodingKeys: String, CodingKey { case text, inputIDs = "input_ids" }
        }
        struct Row: Decodable {
            let rowID: String, text: String, claim: String
            let overLimit: Bool
            let chunks: [Chunk]
            enum CodingKeys: String, CodingKey { case rowID = "row_id", text, claim, overLimit = "over_limit", chunks }
        }
        let cases: [Row], extraCases: [Row]
        enum CodingKeys: String, CodingKey { case cases, extraCases = "extra_cases" }
        var rows: [Row] { cases + extraCases }
    }
    struct Edges: Decodable {
        struct Encoding: Decodable { let text: String; let ids: [Int32] }
        struct Packing: Decodable { let text: String; let sentences: [String]; let chunks: [String] }
        struct Pair: Decodable { let chunk: String; let claim: String; let ids: [Int32] }
        let encodings: [Encoding], packing: [Packing], pairs: [Pair]
    }
    static func fixture(_ name: String) throws -> Data {
        try Data(contentsOf: conformance.appendingPathComponent(name))
    }
    static func vectors() throws -> Vectors {
        try JSONDecoder().decode(Vectors.self, from: fixture("cross_encoder_judge_v1.json"))
    }
    static func edges() throws -> Edges {
        try JSONDecoder().decode(Edges.self, from: fixture("cross_encoder_tokenizer_edges_v1.json"))
    }
    static func tokenizer() throws -> CrossEncoderTokenizer {
        try CrossEncoderTokenizer(url: conformance.appendingPathComponent("cross_encoder_tokenizer_v1.json"))
    }
    static func manifest() -> [String: Any] {
        ["schema_version": 2, "architecture": "cross-encoder-judge-v1", "runtime": "coreai",
         "prompt_format": "cross-encoder-nli-chunkmax-v1", "template_sha256": digest,
         "files": ["model": "model.aimodel", "tokenizer": "tokenizer.json"], "max_tokens": 512]
    }
    static func files(_ tokenizer: Data) -> [(String, Data)] {
        [("model.aimodel/main.mlirb", Data("dummy".utf8)), ("tokenizer.json", tokenizer)]
    }

    /// A package directory with `files` and a manifest built from `manifest`
    /// over them, `files_sha256` covering every file.
    private static func package(_ files: [(String, Data)], _ manifest: [String: Any]) throws -> URL {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("bonsai-judge-\(UUID().uuidString)")
        var pins: [String: String] = [:]
        for (path, bytes) in files {
            let url = root.appendingPathComponent(path)
            try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
            try bytes.write(to: url)
            pins[path] = SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined()
        }
        var manifest = manifest
        manifest["files_sha256"] = pins
        try JSONSerialization.data(withJSONObject: manifest).write(to: root.appendingPathComponent(FactJudgePackage.manifestName))
        return root
    }

    private static func refusal(_ files: [(String, Data)], _ manifest: [String: Any]) throws -> String {
        let root = try package(files, manifest)
        defer { try? FileManager.default.removeItem(at: root) }
        do {
            _ = try FactJudgePackage(directory: root, templateSHA256: digest)
            return "loaded"
        } catch FactExtractionError.invalidRequest(let reason) {
            return reason
        }
    }

    @Test func fixtureSHA256Pins() throws {
        for (name, expected) in [
            ("cross_encoder_judge_v1.json", "aad5aefcc79b58c5730a34b0730716c56eae7b2c4c7b861862739bbe99c54361"),
            ("cross_encoder_tokenizer_v1.json", "6b0e712a2c1d21c1aeb78a5206d0e8cab3637d4ac0cfae40c3d7cb3d4ffa9995")
        ] {
            #expect(SHA256.hash(data: try Self.fixture(name)).map { String(format: "%02x", $0) }.joined() == expected)
        }
    }

    @Test func manifestAcceptance() throws {
        let root = try Self.package(Self.files(try Self.fixture("cross_encoder_tokenizer_v1.json")), Self.manifest())
        defer { try? FileManager.default.removeItem(at: root) }
        let package = try FactJudgePackage(directory: root, templateSHA256: Self.digest)
        #expect(package.architecture == "cross-encoder-judge-v1")
        #expect(package.runtime == "coreai")
        #expect(package.promptFormat == "cross-encoder-nli-chunkmax-v1")
        #expect(FactJudgePackage.crossEncoderArchitecture == "cross-encoder-judge-v1")
        #expect(CrossEncoderJudgeText.promptFormat == "cross-encoder-nli-chunkmax-v1")
    }

    @Test func manifestRefusals() throws {
        let files = try Self.files(Self.fixture("cross_encoder_tokenizer_v1.json"))
        func changed(_ key: String, _ value: Any?) -> [String: Any] {
            var result = Self.manifest(); result[key] = value; return result
        }
        let cases: [([String: Any], String)] = [
            (changed("runtime", "candle"), "judge package is for the candle runtime; this port runs coreai"),
            (changed("runtime", nil), "judge package names no runtime"),
            (changed("runtime", "other"), "unsupported judge runtime"),
            (changed("prompt_format", "bonsai-lora-chat-v1"), "judge prompt_format is not the architecture's own"),
            (changed("max_tokens", nil), "judge package names no max_tokens"),
            (changed("max_tokens", 0), "judge max_tokens is outside 1...2047"),
            (changed("max_tokens", 2048), "judge max_tokens is outside 1...2047"),
            (changed("max_tokens", -1), "judge max_tokens is outside 1...2047"),
            (changed("max_tokens", 1.5), "judge manifest is invalid"),
            (changed("files", ["model": "model.aimodel", "tokenizer": "tokenizer.json", "config": "config.json"]), "judge files name the wrong roles"),
            (changed("files", ["base": "model.aimodel", "tokenizer": "tokenizer.json"]), "judge files name the wrong roles"),
            (changed("files", ["model": "tokenizer.json", "tokenizer": "tokenizer.json"]), "judge files name a file files_sha256 does not pin")
        ]
        for (manifest, reason) in cases {
            #expect(try Self.refusal(files, manifest) == reason, "\(manifest)")
        }
    }

    @Test func invalidTokenizerRefused() throws {
        let invalid = Data(#"{"model":{"type":"BPE","vocab":{},"merges":[]}}"#.utf8)
        #expect(try Self.refusal(Self.files(invalid), Self.manifest()) == "cross-encoder judge tokenizer is invalid")
        var json = try #require(JSONSerialization.jsonObject(with: Self.fixture("cross_encoder_tokenizer_v1.json")) as? [String: Any])
        json["normalizer"] = ["type": "NFC"]
        let changed = try JSONSerialization.data(withJSONObject: json)
        #expect(try Self.refusal(Self.files(changed), Self.manifest()) == "cross-encoder judge tokenizer is invalid")
    }

    @Test(arguments: [(0, "[X]"), (128001, "[PAD]"), (128001, ""), (-1, "[X]")])
    func addedTokenConflictsRefused(id: Int, content: String) throws {
        var json = try #require(JSONSerialization.jsonObject(with: Self.fixture("cross_encoder_tokenizer_v1.json")) as? [String: Any])
        var tokens = try #require(json["added_tokens"] as? [[String: Any]])
        var added = try #require(tokens.first)
        added["id"] = id
        added["content"] = content
        tokens.append(added)
        json["added_tokens"] = tokens
        let changed = try JSONSerialization.data(withJSONObject: json)
        #expect(try Self.refusal(Self.files(changed), Self.manifest()) == "cross-encoder judge tokenizer is invalid")
    }

    enum InvalidTokenizerShape: String, CaseIterable {
        case byteFallback, unknownOutOfRange, prependFirst, numericSplit, stripExtraKey
        case pairReordered, clsTwoIDs, padMissing, emptyPiece, vocabThreeElements
    }

    @Test(arguments: InvalidTokenizerShape.allCases)
    func tokenizerShapeRefusals(_ shape: InvalidTokenizerShape) throws {
        var json = try #require(JSONSerialization.jsonObject(with: Self.fixture("cross_encoder_tokenizer_v1.json")) as? [String: Any])
        switch shape {
        case .byteFallback, .unknownOutOfRange, .emptyPiece, .vocabThreeElements:
            var model = try #require(json["model"] as? [String: Any])
            var vocab = try #require(model["vocab"] as? [[Any]])
            switch shape {
            case .byteFallback: model["byte_fallback"] = true
            case .unknownOutOfRange: model["unk_id"] = vocab.count
            case .emptyPiece: vocab[10][0] = ""; model["vocab"] = vocab
            case .vocabThreeElements: vocab[10].append(0); model["vocab"] = vocab
            default: break
            }
            json["model"] = model
        case .prependFirst, .numericSplit:
            var pre = try #require(json["pre_tokenizer"] as? [String: Any])
            var parts = try #require(pre["pretokenizers"] as? [[String: Any]])
            if shape == .prependFirst { parts[0]["prepend_scheme"] = "first" }
            else { parts[0]["split"] = 1 }
            pre["pretokenizers"] = parts
            json["pre_tokenizer"] = pre
        case .stripExtraKey:
            var normalizer = try #require(json["normalizer"] as? [String: Any])
            var parts = try #require(normalizer["normalizers"] as? [[String: Any]])
            parts[2]["extra"] = true
            normalizer["normalizers"] = parts
            json["normalizer"] = normalizer
        case .pairReordered, .clsTwoIDs:
            var post = try #require(json["post_processor"] as? [String: Any])
            if shape == .pairReordered {
                var pair = try #require(post["pair"] as? [[String: Any]])
                pair.swapAt(1, 3)
                post["pair"] = pair
            } else {
                var specials = try #require(post["special_tokens"] as? [String: [String: Any]])
                var cls = try #require(specials["[CLS]"])
                cls["ids"] = [1, 2]
                specials["[CLS]"] = cls
                post["special_tokens"] = specials
            }
            json["post_processor"] = post
        case .padMissing:
            let added = try #require(json["added_tokens"] as? [[String: Any]])
            json["added_tokens"] = added.filter { ($0["content"] as? String) != "[PAD]" }
        }
        let changed = try JSONSerialization.data(withJSONObject: json)
        #expect(try Self.refusal(Self.files(changed), Self.manifest()) == "cross-encoder judge tokenizer is invalid", "\(shape.rawValue)")
    }
}
