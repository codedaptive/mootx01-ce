// Speaker-label and negation-clause protection spans for learned compression.

import Foundation

extension LearnedEvidenceCompressor {
    /// Preserve the complete speaker label and the clause carrying negation.
    /// Named entities and date/number words are additionally retained by the
    /// token policy. Explicit source spans supplied by callers remain stronger.
    public static func sourceProtectionSpans(_ text: String) -> [EvidenceSpan] {
        let words = units(text)
        var protected: [EvidenceSpan] = []
        if let colon = words.prefix(12).firstIndex(where: { $0.text.contains(":") }),
           let first = words.first {
            let last = words[colon].span
            protected.append(.init(startScalar: first.span.startScalar, endScalar: last.endScalar,
                startUTF8Byte: first.span.startUTF8Byte, endUTF8Byte: last.endUTF8Byte))
        }
        for (index, word) in words.enumerated() {
            let lower = word.text.lowercased().trimmingCharacters(in: .punctuationCharacters)
            guard ["not", "no", "never", "without", "cannot", "can't", "doesn't", "didn't", "isn't"].contains(lower) else { continue }
            let tail = words[index...]
            let last = tail.first(where: { $0.text.contains(where: { ".!?;".contains($0) }) }) ?? words.last!
            protected.append(.init(startScalar: word.span.startScalar, endScalar: last.span.endScalar,
                startUTF8Byte: word.span.startUTF8Byte, endUTF8Byte: last.span.endUTF8Byte))
        }
        return protected
    }
}
