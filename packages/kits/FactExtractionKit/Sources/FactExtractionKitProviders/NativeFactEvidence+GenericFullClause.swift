import FactExtractionKit
import Foundation

extension NativeFactEvidence {
    static func genericFullClause(subject: String, object: String,
                                  request: ShapedFactRequest, lines: [SourceLine]) -> CanonicalFactInput? {
        guard name(subject), !["I", "My", "Me", "User", "Assistant"].contains(subject),
              request.request.eligibleSourceSpans.count == 1 else { return nil }
        let relationships: Set<String> = ["niece", "nephew", "cousin", "dad", "father", "mother", "mom",
            "sister", "brother", "boss", "coworker", "colleague", "friend", "son", "daughter", "husband", "wife", "partner"]
        let source = request.request.sourceText
        let sourceBytes = Array(source.utf8)
        // Resolve one exact source sentence before considering its grammar.
        // Even a second unsuitable co-occurrence makes the binding ambiguous.
        var quotes: [(String, SourceLine)] = []
        for original in source.components(separatedBy: "\n") {
            var start = original.startIndex
            for index in original.indices {
                let end = original.index(after: index)
                if ".!?。！？".contains(original[index]), end == original.endIndex || original[end].isWhitespace {
                    let quote = String(original[start..<end]).trimmingCharacters(in: .whitespaces)
                    if !quote.isEmpty { quotes.append((quote, sourceLines(quote)[0])) }
                    start = end
                }
            }
            let quote = String(original[start...]).trimmingCharacters(in: .whitespaces)
            if !quote.isEmpty { quotes.append((quote, sourceLines(quote)[0])) }
        }
        // Count every sentence that mentions the subject and value before
        // requiring the survivor to occur once in the source. A repeated
        // sentence contained in a longer one ("My nephew X is Y. X is Y.")
        // is a second mention, not a sentence to drop.
        let possible = quotes.filter { quote, _ in
            quote.contains(subject) && quote.components(separatedBy: object).count == 2
        }
        guard possible.count == 1, source.components(separatedBy: possible[0].0).count == 2 else { return nil }
        var candidates: [CanonicalFactInput] = []
        for (evidence, line) in possible where safeBody(line.body) {
            guard !evidence.hasSuffix("?"),
                  lines.contains(where: { safeBody($0.body) && String(decoding: sourceBytes[$0.start..<$0.end], as: UTF8.self).contains(evidence) }) else { continue }
            let requested = request.attribution?.trimmingCharacters(in: .whitespacesAndNewlines)
            if let requested, !requested.isEmpty, requested != line.speaker { continue }
            var clause = line.body.trimmingCharacters(in: .whitespaces)
            while clause.last == "." || clause.last == "!" { clause.removeLast() }
            clause = clause.trimmingCharacters(in: .whitespaces)
            for clause in [clause] where !hasScopeMarker(clause) && !words(clause).contains("not") {
                guard clause.components(separatedBy: subject).count == 2,
                      clause.components(separatedBy: object).count == 2,
                      let subjectRange = clause.range(of: subject),
                      let valueRange = clause.range(of: object),
                      subjectRange.upperBound <= valueRange.lowerBound,
                      valueRange.upperBound == clause.endIndex else { continue }
                var prefix = String(clause[..<subjectRange.lowerBound]).trimmingCharacters(in: .whitespaces)
                if prefix.hasSuffix(",") { prefix.removeLast(); prefix = prefix.trimmingCharacters(in: .whitespaces) }
                if !prefix.isEmpty {
                    guard prefix.hasPrefix("My "), relationships.contains(String(prefix.dropFirst(3))) else { continue }
                }
                let separator = String(clause[subjectRange.upperBound..<valueRange.lowerBound])
                guard !separator.isEmpty,
                      separator.trimmingCharacters(in: .whitespaces).isEmpty ||
                      (separator.hasPrefix(",") && separator.dropFirst().allSatisfy { $0 == " " || $0 == "\t" }) else { continue }
                guard evidence.unicodeScalars.count <= FactGroundingValidator.maximumEvidenceCharacters else { continue }
                let proof = line.speaker.flatMap {
                    SourceAttributionProof.createInChunk(source: source, quote: evidence, speaker: $0,
                        sourceDigest: request.request.sourceDigest, chunkSpan: request.request.eligibleSourceSpans[0])
                }
                if line.speaker != nil && proof == nil { continue }
                let candidate = FactCandidate(subject: subject, predicate: "other_fact", object: object,
                    evidenceQuote: evidence, confidence: 0.5, assertionKind: .asserted, sourceAttributionProof: proof)
                candidates.append(CanonicalFactInput(candidate: candidate, polarity: .positive,
                    modality: .factual, attribution: line.speaker))
            }
        }
        return candidates.count == 1 ? candidates[0] : nil
    }
}
