// The WordPiece tokenizer the factory builds.
//
// Failure mode: a WordPiece split that disagrees with the reference
// tokenizer.

import Testing
import Foundation
import SynapseKit
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("WordPieceTokenizer", .scratchDirectory)
struct WordPieceTokenizerTests {

    private let vocab = ["[PAD]", "[UNK]", "[CLS]", "[SEP]", "hello", "world", "##ing", "play", "!"]

    @Test("greedy longest match with ## continuation, [CLS]/[SEP] framing, punctuation split")
    func referenceSplit() throws {
        let tokenizer = try WordPieceTokenizer(vocabularyLines: vocab, vocabID: "t", maxTokens: 32)
        #expect(tokenizer.tokenize("Hello playing world!") == [2, 4, 7, 6, 5, 8, 3])
    }

    @Test("accents are stripped and an undecomposable word is [UNK]")
    func accentsAndUnknown() throws {
        let tokenizer = try WordPieceTokenizer(vocabularyLines: vocab, vocabID: "t", maxTokens: 32)
        #expect(tokenizer.tokenize("héllo zzz") == [2, 4, 1, 3])
    }

    @Test("truncation keeps [SEP] and fits maxTokens")
    func truncation() throws {
        let tokenizer = try WordPieceTokenizer(vocabularyLines: vocab, vocabID: "t", maxTokens: 4)
        #expect(tokenizer.tokenize("hello world hello world") == [2, 4, 5, 3])
    }

    @Test("a vocabulary without the special tokens is rejected")
    func missingSpecials() {
        #expect(throws: CorpusKitError.self) {
            _ = try WordPieceTokenizer(vocabularyLines: ["hello", "world"], vocabID: "t", maxTokens: 8)
        }
    }
}
