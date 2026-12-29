// Whitespace word units and token-score checks for learned compression.

import Foundation

extension LearnedEvidenceCompressor {
    struct Unit { let text: String; let span: EvidenceSpan }
    static func units(_ text: String) -> [Unit] {
        let scalars = Array(text.unicodeScalars)
        var bytes = [Int](repeating: 0, count: scalars.count + 1)
        for i in scalars.indices { bytes[i + 1] = bytes[i] + scalars[i].utf8.count }
        var result: [Unit] = []; var i = 0
        while i < scalars.count {
            if isPythonWhitespace(scalars[i]) { i += 1; continue }
            let start = i
            while i < scalars.count && !isPythonWhitespace(scalars[i]) { i += 1 }
            result.append(.init(text: String(String.UnicodeScalarView(scalars[start..<i])),
                span: .init(startScalar: start, endScalar: i,
                    startUTF8Byte: bytes[start], endUTF8Byte: bytes[i])))
        }
        return result
    }
    static func overlaps(_ a: EvidenceSpan, _ b: EvidenceSpan) -> Bool {
        a.startScalar < b.endScalar && b.startScalar < a.endScalar
    }
    static func protects(_ word: String, first: Bool) -> Bool {
        let lower = word.lowercased().trimmingCharacters(in: .punctuationCharacters)
        if ["not", "no", "never", "without", "cannot", "can't", "doesn't", "didn't", "isn't"].contains(lower) { return true }
        if word.unicodeScalars.contains(where: { CharacterSet.decimalDigits.contains($0) }) { return true }
        if first && word.hasSuffix(":") { return true }
        if let scalar = word.unicodeScalars.first(where: { CharacterSet.letters.contains($0) }),
           CharacterSet.uppercaseLetters.contains(scalar) { return true }
        return false
    }
    static func valid(_ output: TokenScoreResult, for text: String) -> Bool {
        let scalars = Array(text.unicodeScalars)
        var bytes = [Int](repeating: 0, count: scalars.count + 1)
        for i in scalars.indices { bytes[i + 1] = bytes[i] + scalars[i].utf8.count }
        guard output.coveredSpans == output.scores.map(\.span),
              output.scores.map(\.tokenIndex) == Array(output.scores.indices),
              output.scores.allSatisfy({ $0.keepScore.isFinite && (0...1).contains($0.keepScore) }) else { return false }
        var previous = 0
        for token in output.scores {
            let span = token.span
            guard span.startScalar >= previous, span.endScalar > span.startScalar,
                  span.endScalar <= scalars.count,
                  span.startUTF8Byte == bytes[span.startScalar],
                  span.endUTF8Byte == bytes[span.endScalar] else { return false }
            guard scalars[previous..<span.startScalar].allSatisfy({ isPythonWhitespace($0) }) else { return false }
            previous = span.endScalar
        }
        return scalars[previous...].allSatisfy { isPythonWhitespace($0) }
    }
}
