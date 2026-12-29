// Fixed word spans, separators and a scorer for the G-16 consumer behaviour tests.

import ContextDistillLib
import Foundation
import Testing

// Python str.split()/re.finditer(r"\S+", source) supply the fixed word boundaries,
// as in Oracle/gen_g16_vectors.py whitespace_case; there is no learned-compression
// Python oracle. These tests exercise the consumer APIs, not a test tokenizer.
let behaviourWhitespace = ["\u{1c}", "\u{1d}", "\u{1e}", "\u{1f}", "\u{85}", "\u{2028}", "\u{2029}"]

func behaviourSpan(_ source: String, _ range: Range<Int>) -> EvidenceSpan {
    let scalars = Array(source.unicodeScalars)
    return .init(startScalar: range.lowerBound, endScalar: range.upperBound,
        startUTF8Byte: scalars[..<range.lowerBound].reduce(0) { $0 + $1.utf8.count },
        endUTF8Byte: scalars[..<range.upperBound].reduce(0) { $0 + $1.utf8.count })
}

struct BehaviourTokenScorer: TokenScorer {
    let spans: [EvidenceSpan]

    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult {
        .init(packageID: "g16-behaviour", tokenizerID: "fixed-python-word-spans",
            recipeID: "equal-word-scores", coveredSpans: spans,
            scores: spans.enumerated().map { index, span in
                .init(tokenIndex: index, span: span, keepScore: 0.5)
            }, truncated: false)
    }
}
