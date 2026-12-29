import Foundation
import Testing
@testable import ModelRuntimeKitProviders

struct LLMLinguaXLMTokenizerPinTests {
    struct PinRow: Sendable, CustomTestStringConvertible {
        enum Mutation: Sendable {
            case pinned
            case text(String, String)
            case charsmap([UInt8])
            case charsmapLiteral(String)
            case charsmapTail([UInt8], String, String)
        }
        enum Expect: Sendable { case accept, refuse(String), refuseAny }
        let id: String
        let mutation: Mutation
        let expect: Expect
        init(_ id: String, _ mutation: Mutation, _ expect: Expect) { (self.id, self.mutation, self.expect) = (id, mutation, expect) }
        var testDescription: String { id }
    }
    private static let messageAS = "Expected the XLM-R 250002 Unigram/precompiled asset"
    private static let messagePT = "Unsupported pre-tokenization, truncation or padding"
    private static let messageAP = "Unsupported added tokens or post-processor"
    private static let messageTC = "Truncated charsmap"
    private static let messageTL = "Invalid charsmap trie length"
    private static let messageRT = "Invalid charsmap replacement text"
    private static let messageUV = "Invalid Unigram vocabulary"
    private static func flags(_ piece: String) -> String { "Unsupported added-token behavior for \(piece)" }
    private static func zeros(_ count: Int) -> [UInt8] { [UInt8](repeating: 0, count: count) }
    private static let sFlags = #""content":"<s>","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true"#
    private static let sFlagsPrefix = #""content":"<s>","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"#
    private static let metaspace = #""prepend_scheme":"always","split":true"#
    static let pinRows: [PinRow] = [
        PinRow("pinned", .pinned, .accept),
        PinRow("prefix_space_true", .text(metaspace, #""add_prefix_space":true,"prepend_scheme":"always""#), .accept),
        PinRow("prepend_first", .text(#""prepend_scheme":"always""#, #""prepend_scheme":"first""#), .refuse(messagePT)),
        PinRow("prepend_never", .text(#""prepend_scheme":"always""#, #""prepend_scheme":"never""#), .refuse(messagePT)),
        PinRow("prefix_space_false", .text(metaspace, #""add_prefix_space":false,"prepend_scheme":"always""#), .refuse(messagePT)),
        PinRow("prefix_space_null", .text(metaspace, #""add_prefix_space":null,"prepend_scheme":"always""#), .refuse(messagePT)),
        PinRow("replacement", .text(#""replacement":"▁""#, #""replacement":"_""#), .refuse(messagePT)),
        PinRow("sequence_type", .text(#""type":"Sequence""#, #""type":"Seq""#), .refuse(messagePT)),
        PinRow("one_step", .text(#"{"type":"WhitespaceSplit"},"#, ""), .refuse(messagePT)),
        PinRow("first_step", .text(#"{"type":"WhitespaceSplit"}"#, #"{"type":"Whitespace"}"#), .refuse(messagePT)),
        PinRow("truncation_set", .text(#""truncation":null"#, #""truncation":{}"#), .refuse(messagePT)),
        PinRow("padding_set", .text(#""padding":null"#, #""padding":{}"#), .refuse(messagePT)),
        PinRow("truncation_absent", .text(#""truncation":null,"#, ""), .refuse(messagePT)),
        PinRow("model_type", .text(#""type":"Unigram""#, #""type":"BPE""#), .refuse(messageAS)),
        PinRow("unk_id", .text(#""unk_id":3"#, #""unk_id":0"#), .refuse(messageAS)),
        PinRow("vocab_250001", .text(#"["一7",-10.0],"#, ""), .refuse(messageAS)),
        PinRow("byte_fallback", .text(#""byte_fallback":false"#, #""byte_fallback":true"#), .refuse(messageAS)),
        PinRow("normalizer_type", .text(#""type":"Precompiled""#, #""type":"NFKC""#), .refuse(messageAS)),
        PinRow("charsmap_not_base64", .charsmapLiteral("!!!!"), .refuse(messageAS)),
        PinRow("four_added", .text(#",{"id":250001,"content":"<mask>","single_word":false,"lstrip":true,"rstrip":false,"normalized":false,"special":true}"#, ""), .refuse(messageAP)),
        PinRow("post_type", .text(#""type":"TemplateProcessing""#, #""type":"RobertaProcessing""#), .refuse(messageAP)),
        PinRow("single_sequence", .text(#"{"Sequence":{"id":"A","type_id":0}}"#, #"{"Sequence":{"id":"B","type_id":0}}"#), .refuse(messageAP)),
        PinRow("single_first", .text(#"{"SpecialToken":{"id":"<s>","type_id":0}}"#, #"{"SpecialToken":{"id":"</s>","type_id":0}}"#), .refuse(messageAP)),
        PinRow("mask_lstrip", .text(#""lstrip":true"#, #""lstrip":false"#), .refuse(flags("<mask>"))),
        PinRow("s_lstrip", .text(#""content":"<s>","single_word":false,"lstrip":false"#, #""content":"<s>","single_word":false,"lstrip":true"#), .refuse(flags("<s>"))),
        PinRow("pad_id", .text(#"{"id":1,"content":"<pad>""#, #"{"id":5,"content":"<pad>""#), .refuse(flags("<pad>"))),
        PinRow("eos_single_word", .text(#""content":"</s>","single_word":false"#, #""content":"</s>","single_word":true"#), .refuse(flags("</s>"))),
        PinRow("unk_normalized", .text(#""content":"<unk>","single_word":false,"lstrip":false,"rstrip":false,"normalized":false"#, #""content":"<unk>","single_word":false,"lstrip":false,"rstrip":false,"normalized":true"#), .refuse(flags("<unk>"))),
        PinRow("s_special", .text(sFlags, sFlagsPrefix + #""special":false"#), .refuse(flags("<s>"))),
        PinRow("s_rstrip", .text(#""content":"<s>","single_word":false,"lstrip":false,"rstrip":false"#, #""content":"<s>","single_word":false,"lstrip":false,"rstrip":true"#), .refuse(flags("<s>"))),
        PinRow("s_rstrip_absent", .text(#""content":"<s>","single_word":false,"lstrip":false,"rstrip":false,"#, #""content":"<s>","single_word":false,"lstrip":false,"#), .refuse(flags("<s>"))),
        PinRow("vocab_s", .text(#"["<s>",0.0]"#, #"["<S>",0.0]"#), .refuse("Unexpected special token <s>")),
        PinRow("vocab_mask", .text(#"["<mask>",0.0]"#, #"["<MASK>",0.0]"#), .refuse("Unexpected special token <mask>")),
        PinRow("charsmap_short", .charsmap([0, 4, 0, 0, 0, 0, 0]), .refuse(messageTC)),
        PinRow("trie_zero", .charsmap([0, 0, 0, 0] + zeros(1025)), .refuse(messageTL)),
        PinRow("trie_unaligned", .charsmap([0xFE, 0x03, 0, 0] + zeros(1025)), .refuse(messageTL)),
        PinRow("trie_too_long", .charsmap([0x04, 0x04, 0, 0] + zeros(1025)), .refuse(messageTL)),
        PinRow("strings_unterminated", .charsmap([0, 4, 0, 0] + zeros(1024) + [0x41]), .refuse(messageRT)),
        PinRow("strings_not_utf8", .charsmap([0, 4, 0, 0] + zeros(1024) + [0xFF, 0x00]), .refuse(messageRT)),
        PinRow("empty_piece", .text(#"["一7",-10.0]"#, #"["",-10.0]"#), .refuse(messageUV)),
        PinRow("score_overflow", .text(#"["一7",-10.0]"#, #"["一7",1e999]"#), .refuseAny),
        PinRow("model_absent", .text(#""model":{"#, #""modelx":{"#), .refuseAny),
        PinRow("edge_special_1", .text(sFlags, sFlagsPrefix + #""special":1"#), .accept),
        PinRow("edge_special_2", .text(sFlags, sFlagsPrefix + #""special":2"#), .refuse(flags("<s>"))),
        PinRow("edge_lstrip_0", .text(#""content":"<s>","single_word":false,"lstrip":false"#, #""content":"<s>","single_word":false,"lstrip":0"#), .accept),
        PinRow("edge_prefix_space_1", .text(metaspace, #""add_prefix_space":1,"prepend_scheme":"always""#), .accept),
        PinRow("edge_pad_id_true", .text(#"{"id":1,"content":"<pad>""#, #"{"id":true,"content":"<pad>""#), .accept),
        PinRow("edge_pad_id_float", .text(#"{"id":1,"content":"<pad>""#, #"{"id":1.0,"content":"<pad>""#), .accept),
        PinRow("edge_unk_id_float", .text(#""unk_id":3"#, #""unk_id":3.0"#), .accept),
        PinRow("edge_byte_fallback_0", .text(#""byte_fallback":false"#, #""byte_fallback":0"#), .refuseAny),
        PinRow("charsmap_padded", .charsmap([0, 4, 0, 0] + zeros(1026)), .accept),
        PinRow("edge_base64_trailing_bits", .charsmapTail([0, 4, 0, 0] + zeros(1026), "AA==", "AB=="), .refuse(messageAS)),
        PinRow("edge_base64_unpadded", .charsmapTail([0, 4, 0, 0] + zeros(1026), "==", ""), .refuse(messageAS)),
    ]
    private static let pinnedAsset = Array((assetHead + metaspace + assetTail).utf8)
    private static let pinnedCharsmap = Data([0x00, 0x04, 0x00, 0x00] + zeros(1025)).base64EncodedString()
    private static func replacingOnce(_ find: String, with replacement: String) throws -> [UInt8] {
        let ranges = pinnedAsset.ranges(of: Array(find.utf8))
        try #require(ranges.count == 1, "find must occur exactly once: \(find)")
        var asset = pinnedAsset
        asset.replaceSubrange(ranges[0], with: Array(replacement.utf8))
        return asset
    }
    private static func asset(_ mutation: PinRow.Mutation) throws -> [UInt8] {
        switch mutation {
        case .pinned: return pinnedAsset
        case .text(let find, let replacement): return try replacingOnce(find, with: replacement)
        case .charsmap(let bytes): return try replacingOnce(pinnedCharsmap, with: Data(bytes).base64EncodedString())
        case .charsmapLiteral(let text): return try replacingOnce(pinnedCharsmap, with: text)
        case .charsmapTail(let bytes, let tail, let replacement):
            let encoded = Data(bytes).base64EncodedString()
            try #require(encoded.hasSuffix(tail))
            return try replacingOnce(pinnedCharsmap, with: String(encoded.dropLast(tail.count)) + replacement)
        }
    }
    @Test(arguments: pinRows)
    func testTokenizerAssetPin(row: PinRow) throws {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("xlmr-\(UUID().uuidString).json")
        try Data(Self.asset(row.mutation)).write(to: url)
        defer { try? FileManager.default.removeItem(at: url) }
        switch row.expect {
        case .accept:
            #expect(try LLMLinguaXLMTokenizer(tokenizerURL: url).encode("a b").ids == [0, 4, 5, 2])
        case .refuse(let expected):
            let error = try #require(throws: LLMLinguaXLMTokenizer.TokenizerError.self) {
                try LLMLinguaXLMTokenizer(tokenizerURL: url)
            }
            switch error {
            case .invalidAsset(let message): #expect(message == expected)
            }
        case .refuseAny:
            #expect(throws: (any Error).self) { try LLMLinguaXLMTokenizer(tokenizerURL: url) }
        }
    }
    private static let assetHead: String = {
        var charsmap = Data([0x00, 0x04, 0x00, 0x00])
        charsmap.append(Data(count: 1025))
        let added = [("<s>", 0), ("<pad>", 1), ("</s>", 2), ("<unk>", 3), ("<mask>", 250_001)].map { piece, id in
            #"{"id":\#(id),"content":"\#(piece)","single_word":false,"lstrip":\#(id == 250_001),"rstrip":false,"#
                + #""normalized":false,"special":true}"#
        }
        return #"{"truncation":null,"padding":null,"added_tokens":[\#(added.joined(separator: ","))],"#
            + #""normalizer":{"type":"Precompiled","precompiled_charsmap":"\#(charsmap.base64EncodedString())"},"#
            + #""pre_tokenizer":{"type":"Sequence","pretokenizers":[{"type":"WhitespaceSplit"},"#
            + #"{"type":"Metaspace","replacement":"▁","#
    }()
    private static let assetTail: String = {
        let real = [("<s>", 0.0), ("<pad>", 0.0), ("</s>", 0.0), ("<unk>", 0.0), ("▁a", -1.0), ("▁b", -2.0), ("b", -3.0)]
        let entries = real.map { #"["\#($0.0)",\#($0.1)]"# } + (7..<250_001).map { #"["一\#($0)",-10.0]"# } + [#"["<mask>",0.0]"#]
        return #"}]},"post_processor":{"type":"TemplateProcessing","single":[{"SpecialToken":{"id":"<s>","type_id":0}},"#
            + #"{"Sequence":{"id":"A","type_id":0}},{"SpecialToken":{"id":"</s>","type_id":0}}]},"#
            + #""model":{"type":"Unigram","unk_id":3,"byte_fallback":false,"vocab":[\#(entries.joined(separator: ","))]}}"#
    }()
}
