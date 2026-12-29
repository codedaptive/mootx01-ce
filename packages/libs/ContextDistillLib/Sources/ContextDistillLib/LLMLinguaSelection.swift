// LLMLingua token decoding and percentile projection over native word scores.

import Foundation

public enum LLMLinguaSelection {
    /// Hugging Face fast WordPiece decoder (cleanup=true) and XLM metaspace decoder.
    /// Cleanup occurs on each token before concatenation, including restored aliases.
    public static func decode(tokens: [String], family: LLMLinguaTokenizerFamily) -> String {
        switch family {
        case .wordPiece:
            return tokens.enumerated().map { index, source in
                var token = source
                if index != 0 { token = source.hasPrefix("##") ? String(source.dropFirst(2)) : " " + source }
                for (before, after) in [(" .", "."), (" ?", "?"), (" !", "!"), (" ,", ","),
                    (" ' ", "'"), (" n't", "n't"), (" 'm", "'m"), (" do not", " don't"),
                    (" 's", "'s"), (" 've", "'ve"), (" 're", "'re")] {
                    token = token.replacingOccurrences(of: before, with: after)
                }
                return token
            }.joined()
        case .sentencePiece:
            return tokens.enumerated().map { index, token in
                token.replacingOccurrences(of: "▁", with: index == 0 ? "" : " ")
            }.joined()
        }
    }
    public enum Error: Swift.Error { case invalid(String) }
    public struct Projection: Sendable { public let text: String; public let spans: [EvidenceSpan] }
    /// Matches upstream __compress's cl100k-weighted linear percentile, strict
    /// threshold comparison and tokenizer convert_tokens_to_string; chunks concatenate.
    public static func project(_ result: LLMLinguaScoreResult, source: String, rate: Double) throws -> Projection {
        guard rate.isFinite, rate > 0, rate <= 1, !result.packageID.isEmpty, !result.tokenizerID.isEmpty else {
            throw Error.invalid("invalid native score identity or retention")
        }
        let scalars = Array(source.unicodeScalars)
        var bytes = [0]
        for scalar in scalars { bytes.append(bytes.last! + scalar.utf8.count) }
        var lastEnd = 0, lastChunk = 0
        for word in result.words {
            let s = word.span
            guard !word.text.isEmpty, word.keepScore.isFinite, (0...1).contains(word.keepScore),
                  word.budgetTokenCount > 0, word.budgetTokenCount <= 131072,
                  word.chunkIndex >= lastChunk, word.chunkIndex <= lastChunk + 1,
                  s.startScalar >= lastEnd, s.endScalar > s.startScalar, s.endScalar <= scalars.count,
                  s.startUTF8Byte == bytes[s.startScalar], s.endUTF8Byte == bytes[s.endScalar],
                  scalars[lastEnd..<s.startScalar].allSatisfy({ isPythonWhitespace($0) }) else {
                throw Error.invalid("invalid native word coverage or cl100k weights")
            }
            lastEnd = s.endScalar; lastChunk = word.chunkIndex
        }
        guard scalars[lastEnd...].allSatisfy({ isPythonWhitespace($0) }) else {
            throw Error.invalid("incomplete native word coverage")
        }
        if rate == 1 { return .init(text: source, spans: result.words.map(\.span)) }
        var rendered = "", retained: [EvidenceSpan] = []
        for chunk in 0...lastChunk {
            let words = result.words.filter { $0.chunkIndex == chunk }
            if words.isEmpty { continue }
            let sorted = words.sorted { $0.keepScore < $1.keepScore }
            let total = sorted.reduce(0) { $0 + $1.budgetTokenCount }
            guard total <= 1_000_000 else { throw Error.invalid("native percentile work bound exceeded") }
            // NumPy percentile(method="linear") over the implicitly repeated weights.
            let percentile = min(100, Int(100 * (1 - rate) + 1))
            let rank = Double(total - 1) * Double(percentile) / 100
            func value(_ index: Int) -> Double {
                var end = 0
                for word in sorted { end += word.budgetTokenCount; if index < end { return word.keepScore } }
                return sorted.last!.keepScore
            }
            let lo = Int(rank.rounded(.down)), hi = Int(rank.rounded(.up))
            let threshold = value(lo) + (value(hi) - value(lo)) * (rank - Double(lo))
            let kept = words.filter { $0.keepScore > threshold || (threshold == 1 && $0.keepScore == 1) }
            retained.append(contentsOf: kept.map(\.span))
            rendered += decode(tokens: kept.map(\.text), family: result.family)
        }
        return .init(text: rendered, spans: retained)
    }
}
