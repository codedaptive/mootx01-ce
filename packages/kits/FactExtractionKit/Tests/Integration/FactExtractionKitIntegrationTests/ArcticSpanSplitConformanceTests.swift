import CryptoKit
import Foundation
import Testing
import CorpusKitProviders
import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport

/// The shared `arctic_span_split_v2.json` vector pins the Arctic selector span
/// split (rule `arctic-span-split-v2`, written from
/// the model lab's reference implementation in `shared/common/spans.py` `split`
/// by `arctic_span_split_v2.py`). Swift `RuntimeArcticFactSelector.splitSource`
/// is the rule; the Rust port reads the same file
/// (`rust-providers/src/arctic_selector/tests.rs` tests).
@Suite struct ArcticSpanSplitConformanceTests {
    struct Vector: Decodable {
        struct Case: Decodable {
            let name: String
            let text: String
            let limit: Int
            /// `"arctic"` for the real Arctic vocab (`arctic_vocab`); absent for `vocab`.
            let vocab: String?
            /// `[start_scalar, end_scalar]` per span; absent when `error` is set.
            let spans: [[Int]]?
            let error: Bool?
        }
        struct ArcticVocab: Decodable { let path: String; let sha256: String }
        let rule: String
        let vocab: [String]
        let arctic_vocab: ArcticVocab
        let cases: [Case]
    }

    /// The repository root: this file sits in packages/kits/FactExtractionKit/Tests/Integration/FactExtractionKitIntegrationTests/.
    static let repo = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()

    static func vector() throws -> Vector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/arctic_span_split_v2.json")
        return try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    }

    @Test("splitSource returns exactly the shared vector's spans and errors")
    func sharedVectorSpans() async throws {
        try await offPool {
            let vector = try Self.vector()
            // Int.max: the split measures whole prefixes, so the tokenizer must never truncate.
            #expect(vector.rule == RuntimeArcticFactSelector.spanRuleVersion)
            let small = try WordPieceTokenizer(vocabularyLines: vector.vocab, vocabID: "arctic-span-split-small",
                                               maxTokens: Int.max)
            // The real-vocab cases read the Arctic vocab.txt at its repo path, checked first.
            let arcticURL = Self.repo.appendingPathComponent(vector.arctic_vocab.path)
            let digest = SHA256.hash(data: try Data(contentsOf: arcticURL)).map { String(format: "%02x", $0) }.joined()
            try #require(digest == vector.arctic_vocab.sha256)
            let arctic = try WordPieceTokenizer(contentsOf: arcticURL, vocabID: "arctic-span-split-arctic", maxTokens: Int.max)
            #expect(!vector.cases.isEmpty)
            for c in vector.cases {
                let tokenizer = c.vocab == "arctic" ? arctic : small
                if c.error == true {
                    #expect(throws: FactExtractionError.self, "\(c.name)") {
                        try RuntimeArcticFactSelector.splitSource(text: c.text, maximumContentTokens: c.limit,
                                                                  tokenizer: tokenizer)
                    }
                    continue
                }
                let result = try? RuntimeArcticFactSelector.splitSource(text: c.text, maximumContentTokens: c.limit,
                                                                        tokenizer: tokenizer)
                #expect(result != nil, "\(c.name): expected spans")
                guard let spans = result else { continue }
                let observed = spans.map { [$0.startScalar, $0.endScalar] }
                #expect(observed == c.spans, "\(c.name): observed \(observed)")
                #expect(spans.map(\.text).joined() == c.text, "\(c.name): spans do not rebuild the source")
                let scalars = Array(c.text.unicodeScalars)
                for span in spans {
                    #expect(span.text == String(String.UnicodeScalarView(scalars[span.startScalar..<span.endScalar])),
                            "\(c.name): span text differs from its scalar range")
                }
            }
        }
    }
}
