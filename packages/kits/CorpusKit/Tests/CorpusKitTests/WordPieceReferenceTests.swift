// `WordPieceTokenizer.tokenize` pinned against the reference BERT pipeline:
// the HF `tokenizers` crate (BertNormalizer, BertPreTokenizer, WordPiece)
// loading the Arctic span encoder's tokenizer.json. The ids live in the shared
// vector
//   packages/kits/CorpusKit/Tests/Conformance/wordpiece_reference_v1.json
// which the Rust test `rust-providers/tests/wordpiece_reference_tests.rs`
// reads too, so both ports assert the same ids from one file.
//
// The vocabulary is the bundled `minilm-l6-v2-w60/vocab.txt`, byte-identical
// to the Arctic vocab.txt; the test hashes it against the vector's
// `vocab_sha256` so a vocabulary swap fails here instead of passing against
// ids generated over a different table.
//
// Failure modes: control or whitespace scalars dropped instead of split (or
// the reverse), lowercase applied before accent stripping, a CJK range or
// punctuation rule that differs from the crate's, a Unicode category read
// from newer tables than the crate's Unicode 9.0 ones.

import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders

private struct WordPieceReferenceCase: Decodable {
    let name: String
    let text: String
    let ids: [Int32]
}

private struct WordPieceReferenceVector: Decodable {
    let vocab_sha256: String
    let max_tokens: Int
    let cases: [WordPieceReferenceCase]
}

/// `CorpusKit/Tests/Conformance/wordpiece_reference_v1.json`, located from
/// this file (#filePath = …/CorpusKit/Tests/CorpusKitTests/<file>).
private func wordPieceReferenceVectorURL() -> URL {
    URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent() // CorpusKitTests/
        .deletingLastPathComponent() // Tests/
        .appendingPathComponent("Conformance/wordpiece_reference_v1.json")
}

@Suite("WordPieceTokenizer reference parity")
struct WordPieceReferenceTests {

    @Test("tokenize reproduces every reference id array in wordpiece_reference_v1.json")
    func everyCaseMatchesTheReferenceIDs() throws {
        let vector = try JSONDecoder().decode(
            WordPieceReferenceVector.self, from: Data(contentsOf: wordPieceReferenceVectorURL()))
        try #require(!vector.cases.isEmpty)

        let vocabURL = try #require(Bundle.module.url(
            forResource: "vocab", withExtension: "txt", subdirectory: "minilm-l6-v2-w60"))
        let vocabData = try Data(contentsOf: vocabURL)
        try #require(SpanEncoderFactory.hexDigest(of: vocabData) == vector.vocab_sha256,
                     "bundled vocab.txt is not the vocabulary the reference ids were generated with")

        let tokenizer = try WordPieceTokenizer(contentsOf: vocabURL, vocabID: "arctic", maxTokens: vector.max_tokens)
        for referenceCase in vector.cases {
            #expect(tokenizer.tokenize(referenceCase.text) == referenceCase.ids, "\(referenceCase.name)")
        }
    }
}
