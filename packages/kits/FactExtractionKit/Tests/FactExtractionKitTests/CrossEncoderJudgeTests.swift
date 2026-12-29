import Foundation
import FactExtractionKit
@testable import FactExtractionKitProviders
import Testing

@Suite struct CrossEncoderJudgeTests {
    @Test func minimalTokenizerLoads() throws {
        try withMinimalTokenizer { url in
            let tokenizer = try CrossEncoderTokenizer(url: url)
            #expect(tokenizer.pairIDs("a", "a", maxTokens: 8) == [1, 4, 2, 4, 2])
        }
    }

    @Test(arguments: [("[CLS]", 0), ("[SEP]", 0), ("[CLS]", 2147483647), ("[SEP]", 2147483647)])
    func templateSpecialIDAccepted(special: String, id: Int) throws {
        try withMinimalTokenizer(clsID: special == "[CLS]" ? id : 1, sepID: special == "[SEP]" ? id : 2) { url in
            let tokenizer = try CrossEncoderTokenizer(url: url)
            let expected: [Int32]
            switch (special, id) {
            case ("[CLS]", 0): expected = [0, 4, 2, 4, 2]
            case ("[SEP]", 0): expected = [1, 4, 0, 4, 0]
            case ("[CLS]", 2147483647): expected = [2147483647, 4, 2, 4, 2]
            case ("[SEP]", 2147483647): expected = [1, 4, 2147483647, 4, 2147483647]
            default:
                Issue.record("Unexpected special token case")
                return
            }
            #expect(tokenizer.pairIDs("a", "a", maxTokens: 8) == expected)
        }
    }

    @Test(arguments: [("[CLS]", -1), ("[SEP]", -1), ("[CLS]", 2147483648), ("[SEP]", 2147483648)])
    func templateSpecialIDRefused(special: String, id: Int) throws {
        try withMinimalTokenizer(clsID: special == "[CLS]" ? id : 1, sepID: special == "[SEP]" ? id : 2) { url in
            #expect(throws: FactExtractionError.invalidRequest("cross-encoder judge tokenizer is invalid")) {
                try CrossEncoderTokenizer(url: url)
            }
        }
    }

    private func withMinimalTokenizer<T>(clsID: Int = 1, sepID: Int = 2, _ body: (URL) throws -> T) throws -> T {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let url = directory.appendingPathComponent("tokenizer.json")
        let json = #"""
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
           "special_tokens":{"[CLS]":{"id":"[CLS]","ids":[\#(clsID)],"tokens":["[CLS]"]},"[SEP]":{"id":"[SEP]","ids":[\#(sepID)],"tokens":["[SEP]"]}}},
         "decoder":{"type":"Metaspace","replacement":"▁","prepend_scheme":"always","split":true},
         "model":{"type":"Unigram","unk_id":3,"byte_fallback":false,"vocab":[["[PAD]",0.0],["[CLS]",0.0],["[SEP]",0.0],["[UNK]",0.0],["▁a",-1.0]]}}
        """#
        try Data(json.utf8).write(to: url)
        return try body(url)
    }

    @Test func claimEscapesAsPythonEnsureASCII() {
        let candidate = FactJudgeCandidate(template: "event", variant: nil,
            fields: ["z": "é\u{201C}😀\u{7F}\u{01}\t\"\\", "a": ""])
        #expect(CrossEncoderJudgeText.claim(candidate)
            == #"{"fields": {"a": "", "z": "\u00e9\u201c\ud83d\ude00\u007f\u0001\t\"\\"}, "template": "event"}"#)
    }
}
