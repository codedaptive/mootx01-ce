#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

@Suite struct ArcticMemberTokenizerTests {
    static let refusal = FactExtractionError.invalidRequest("invalid Arctic finder member")
    static let folders = Result { try makeFolders() }
    static let xlmR = Result {
        try ArcticMemberTokenizer(directory: folders.get().appendingPathComponent("xlmr"), file: .tokenizerJSON, vocabID: "xlmr")
    }
    static let wordPiece = Result {
        try ArcticMemberTokenizer(directory: folders.get().appendingPathComponent("wordpiece"), file: .vocabTxt, vocabID: "wp")
    }

    @Test(arguments: [
        ("wordpiece", ArcticMemberTokenizer.File?.some(.vocabTxt)),
        ("xlmr", .some(.tokenizerJSON)),
        ("both", nil),
        ("neither", nil),
    ])
    func present(folder: String, expected: ArcticMemberTokenizer.File?) throws {
        let directory = try Self.folders.get().appendingPathComponent(folder)
        guard let expected else {
            #expect(throws: Self.refusal) { try ArcticMemberTokenizer.File.present(in: directory) }
            return
        }
        #expect(try ArcticMemberTokenizer.File.present(in: directory) == expected)
    }

    /// nil expected: refused as "invalid Arctic finder member".
    @Test(arguments: [
        ("bert-json", ArcticMemberTokenizer.File.tokenizerJSON, Int32?.none),
        ("empty-json", .tokenizerJSON, nil),
        ("xlmr", .tokenizerJSON, 1),
        ("wordpiece", .vocabTxt, 3),
    ])
    func initialize(folder: String, file: ArcticMemberTokenizer.File, expected: Int32?) throws {
        let directory = try Self.folders.get().appendingPathComponent(folder)
        guard let expected else {
            #expect(throws: Self.refusal) { try ArcticMemberTokenizer(directory: directory, file: file, vocabID: folder) }
            return
        }
        let tokenizer = try ArcticMemberTokenizer(directory: directory, file: file, vocabID: folder)
        #expect(tokenizer.padTokenID == expected)
        #expect(tokenizer.file == file)
    }

    /// Ids over the synthetic asset: <s> 0, </s> 2, <unk> 3, "▁a" 4, "▁b" 5, "b" 6; over the
    /// WordPiece vocabulary: [UNK] 0, [CLS] 1, [SEP] 2, hello 4, world 5, "[" 6, "]" 7, sep 8.
    /// nil expected: refused as `RuntimeFailure.reservedMarker`.
    static let tokenizeRows: [(xlm: Bool, text: String, expected: [Int32]?)] = [
        (true, "a b", [0, 4, 5, 2]),
        (true, "ab", [0, 4, 6, 2]),
        (true, "  a\tb ", [0, 4, 5, 2]),
        (true, "z", [0, 3, 2]),
        (true, "<b>", [0, 3, 6, 3, 2]),
        (true, "", [0, 2]),
        (true, "a <s> b", nil),
        (true, "<pad>", nil),
        (true, "a</s>", nil),
        (true, "<unk>b", nil),
        (true, "a <mask>", nil),
        (true, "<s>\u{301}", nil),
        (false, "Hello world", [1, 4, 5, 2]),
        (false, "hello [SEP] world", [1, 4, 6, 8, 7, 5, 2]),
        (false, "[SEP]", [1, 6, 8, 7, 2]),
        (false, "xyz", [1, 0, 2]),
    ]

    @Test(arguments: tokenizeRows)
    func tokenize(xlm: Bool, text: String, expected: [Int32]?) throws {
        let tokenizer = try (xlm ? Self.xlmR : Self.wordPiece).get()
        guard let expected else {
            #expect(throws: RuntimeFailure.reservedMarker) { try tokenizer.tokenize(text) }
            return
        }
        #expect(try tokenizer.tokenize(text) == expected)
    }
}

/// Writes the member folders once per process: each holds `member_manifest.json` and `selector.aimodel`,
/// so only the tokenizer files differ.
private func makeFolders() throws -> URL {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("ArcticMemberTokenizerTests-\(UUID().uuidString)")
    let vocab = ["[UNK]", "[CLS]", "[SEP]", "[PAD]", "hello", "world", "[", "]", "sep"].joined(separator: "\n")
    let bert = #"{"model":{"type":"WordPiece","unk_token":"[UNK]","vocab":{"[PAD]":0,"[UNK]":1,"[CLS]":2,"[SEP]":3}},"#
        + #""normalizer":{"type":"BertNormalizer"},"truncation":null,"padding":null}"#
    let members: [String: [String: Data]] = [
        "wordpiece": ["vocab.txt": Data(vocab.utf8)],
        "xlmr": ["tokenizer.json": Data(pinnedXLMRAsset().utf8)],
        "both": ["vocab.txt": Data(vocab.utf8), "tokenizer.json": Data("{}".utf8)],
        "neither": [:],
        "bert-json": ["tokenizer.json": Data(bert.utf8)],
        "empty-json": ["tokenizer.json": Data("{}".utf8)],
    ]
    for (name, files) in members {
        let folder = root.appendingPathComponent(name)
        try FileManager.default.createDirectory(at: folder.appendingPathComponent("selector.aimodel"), withIntermediateDirectories: true)
        try Data("{}".utf8).write(to: folder.appendingPathComponent("member_manifest.json"))
        for (file, bytes) in files { try bytes.write(to: folder.appendingPathComponent(file)) }
    }
    return root
}

/// A tokenizer.json inside the XLM-R pin `LLMLinguaXLMTokenizer.init` checks: 250,002 Unigram pieces
/// (specials at 0-3 and 250001, three real pieces at 4-6, filler "一<n>" that no test text holds), an
/// all-zero charsmap trie (256 units: no byte is rewritten and no edge leaves the trie) and the pinned
/// pre-tokenizer, added tokens and post-processor.
private func pinnedXLMRAsset() -> String {
    let real = [("<s>", 0.0), ("<pad>", 0.0), ("</s>", 0.0), ("<unk>", 0.0), ("▁a", -1.0), ("▁b", -2.0), ("b", -3.0)]
    let entries = real.map { #"["\#($0.0)",\#($0.1)]"# } + (7..<250_001).map { #"["一\#($0)",-10.0]"# } + [#"["<mask>",0.0]"#]
    var charsmap = Data([0x00, 0x04, 0x00, 0x00])
    charsmap.append(Data(count: 1025))
    let added = [("<s>", 0), ("<pad>", 1), ("</s>", 2), ("<unk>", 3), ("<mask>", 250_001)].map { piece, id in
        #"{"id":\#(id),"content":"\#(piece)","single_word":false,"lstrip":\#(id == 250_001),"rstrip":false,"#
            + #""normalized":false,"special":true}"#
    }
    return #"{"truncation":null,"padding":null,"added_tokens":[\#(added.joined(separator: ","))],"#
        + #""normalizer":{"type":"Precompiled","precompiled_charsmap":"\#(charsmap.base64EncodedString())"},"#
        + #""pre_tokenizer":{"type":"Sequence","pretokenizers":[{"type":"WhitespaceSplit"},"#
        + #"{"type":"Metaspace","replacement":"▁","add_prefix_space":true,"prepend_scheme":"always"}]},"#
        + #""post_processor":{"type":"TemplateProcessing","single":[{"SpecialToken":{"id":"<s>","type_id":0}},"#
        + #"{"Sequence":{"id":"A","type_id":0}},{"SpecialToken":{"id":"</s>","type_id":0}}]},"#
        + #""model":{"type":"Unigram","unk_id":3,"byte_fallback":false,"vocab":[\#(entries.joined(separator: ","))]}}"#
}
#endif
