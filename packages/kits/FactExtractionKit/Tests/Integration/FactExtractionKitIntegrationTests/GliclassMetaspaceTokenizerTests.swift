import Foundation
import Testing
@testable import FactExtractionKitProviders
import ModelRuntimeKit

@Suite struct GliclassMetaspaceTokenizerTests {
    static let conformance = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().appendingPathComponent("Conformance")
    static let fixture = conformance.appendingPathComponent("gliclass_metaspace_tokenizer_v1.json")

    struct Vector: Decodable {
        struct Case: Decodable { let name: String; let labels: [String]; let text: String; let ids: [Int32] }
        let tokenizer: String
        let cases: [Case]
    }

    enum Refusal: String, CaseIterable, Sendable {
        case neitherShape, prependFirst, noByteFallback, unkOutsideVocab, mergeOutsideVocab
        case missingSeparator, noPad, twoPads, singleWithoutOpen, openWithTwoIDs
    }

    static func root() throws -> [String: Any] {
        try #require(JSONSerialization.jsonObject(with: Data(contentsOf: fixture)) as? [String: Any])
    }

    static func encoder(_ root: [String: Any]) throws -> GliclassPromptEncoder {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("gliclass-metaspace-\(UUID()).json")
        defer { try? FileManager.default.removeItem(at: url) }
        try JSONSerialization.data(withJSONObject: root).write(to: url)
        return try GliclassPromptEncoder(tokenizerURL: url)
    }

    static func refused(_ refusal: Refusal, _ root: [String: Any]) -> [String: Any] {
        var root = root, model = root["model"] as? [String: Any] ?? [:]
        var post = root["post_processor"] as? [String: Any] ?? [:]
        let added = root["added_tokens"] as? [[String: Any]] ?? []
        switch refusal {
        case .neitherShape: root["pre_tokenizer"] = ["type": "Whitespace"]
        case .prependFirst:
            root["pre_tokenizer"] = ["type": "Metaspace", "replacement": "\u{2581}", "prepend_scheme": "first", "split": true]
        case .noByteFallback: model["byte_fallback"] = false
        case .unkOutsideVocab: model["unk_token"] = "<missing>"
        case .mergeOutsideVocab: model["merges"] = [["\u{2581}", "z"]]
        case .missingSeparator: root["added_tokens"] = added.filter { $0["content"] as? String != "<<SEP>>" }
        case .noPad: root["added_tokens"] = added.filter { $0["content"] as? String != "<pad>" }
        case .twoPads: root["added_tokens"] = added + [["id": 400, "content": "[PAD]", "special": true]]
        case .singleWithoutOpen:
            post["single"] = [["Sequence": ["id": "A", "type_id": 0]], ["SpecialToken": ["id": "<eos>", "type_id": 0]]]
        case .openWithTwoIDs: post["special_tokens"] = ["<bos>": ["id": "<bos>", "ids": [2, 2], "tokens": ["<bos>", "<bos>"]],
                                                        "<eos>": ["id": "<eos>", "ids": [1], "tokens": ["<eos>"]]]
        }
        root["model"] = model
        root["post_processor"] = post
        return root
    }

    @Test("prompt ids equal the HF tokenizers reference over the Metaspace fixture, with array or string merges")
    func ids() throws {
        let vector = try JSONDecoder().decode(Vector.self, from: Data(contentsOf: Self.conformance
            .appendingPathComponent("gliclass_metaspace_prompt_ids_v1.json")))
        #expect(vector.tokenizer == "gliclass_metaspace_tokenizer_v1.json")
        var stringMerges = try Self.root(), model = try #require(stringMerges["model"] as? [String: Any])
        model["merges"] = (model["merges"] as? [[String]] ?? []).map { $0.joined(separator: " ") }
        stringMerges["model"] = model
        for (form, encoder) in [("arrays", try Self.encoder(Self.root())), ("strings", try Self.encoder(stringMerges))] {
            for row in vector.cases {
                #expect(encoder.ids(labels: row.labels, text: row.text) == row.ids, "\(form) \(row.name)")
            }
        }
    }

    @Test("vocabulary entries keep their exact scalars: canonical equivalents and a leading U+FEFF stay distinct", arguments: [
        ("\u{E0}", [Int32(403), 1]), ("a\u{300}", [404, 1]), ("a", [260, 1]),
    ] as [(String, [Int32])])
    func vocabularyScalars(text: String, expectedSuffix: [Int32]) throws {
        var root = try Self.root(), model = try #require(root["model"] as? [String: Any])
        func literal(_ text: String) -> NSString {
            let units = Array(text.utf16)
            return NSString(characters: units, length: units.count)
        }
        let vocab = NSMutableDictionary(dictionary: try #require(model["vocab"] as? NSDictionary))
        for (token, id) in [("\u{300}", 400), ("\u{E0}", 401), ("a\u{300}", 402), ("\u{2581}\u{E0}", 403), ("\u{2581}a\u{300}", 404),
                            ("\u{FEFF}", 405), ("\u{FEFF}a", 406)] {
            vocab[literal(token)] = id
        }
        #expect(vocab.count == 317)
        model["vocab"] = vocab
        model["merges"] = (model["merges"] as? [Any] ?? []) + [["a", "\u{300}"], ["\u{2581}", "\u{E0}"], ["\u{2581}", "a\u{300}"],
                                                               ["\u{FEFF}", "a"]].map { NSArray(array: $0.map(literal)) }
        root["model"] = model
        #expect(Array(try Self.encoder(root).ids(labels: ["x"], text: text).suffix(2)) == expectedSuffix)
    }

    @Test("tokens come from the file's added tokens and single template", arguments: [
        ("gliclass_tokenizer_v1.json", [Int32(50_281), 50_282, 50_368, 50_369, 50_283], "[CLS]", "[SEP]",
         ["<<LABEL>>", "<<SEP>>", "[CLS]", "[SEP]"]),
        ("gliclass_metaspace_tokenizer_v1.json", [2, 1, 310, 311, 0], "<bos>", "<eos>",
         ["<<LABEL>>", "<<SEP>>", "[CLS]", "[SEP]", "<bos>", "<eos>"]),
    ])
    func tokens(file: String, ids: [Int32], open: String, close: String, reserved: [String]) throws {
        let tokens = try GliclassPromptEncoder(tokenizerURL: Self.conformance.appendingPathComponent(file)).tokens
        #expect([tokens.open, tokens.close, tokens.label, tokens.separator, tokens.pad] == ids)
        #expect(tokens.openToken == open)
        #expect(tokens.closeToken == close)
        #expect(tokens.reservedMarkers == reserved)
    }

    @Test("a file of neither shape, or without the prompt's ids, fails the load", arguments: Refusal.allCases)
    func refusal(_ refusal: Refusal) throws {
        let root = Self.refused(refusal, try Self.root())
        #expect(throws: RuntimeFailure.assetMismatch) { _ = try Self.encoder(root) }
    }
}
