import Foundation
import CorpusKit
#if canImport(NaturalLanguage)
import NaturalLanguage
#endif
import EideticLib
import LatticeLib

extension EnrichmentStage {

    // Grammar-v1 trailer delimiters — used by `trailer(forContent:)` only.
    fileprivate static let trailerOpen = "(*["
    fileprivate static let trailerClose = "]*)"

    /// Builds the grammar-v1 trailer for an item's verbatim content, or ""
    /// when no noun anchors. The trailer is appended to the DISTILLED
    /// rendering only — the verbatim body is never touched.
    ///
    /// Fact shape per anchored noun: `entity: <noun>` plus `fdc: <label>`
    /// for the noun's own frame label and `kind: <parent label>` for its
    /// FDC ancestor — the hypernym chain the register-gap misses need
    /// ("painting" → arts). Labels are deduplicated across nouns; the
    /// first-seen order is preserved.
    static func trailer(forContent content: String) -> String {
        var facts: [(label: String, value: String)] = []
        var seenValues = Set<String>()
        var seenNouns = Set<String>()

        // Multi-word entity pre-pass: greedy longest-match of content
        // n-grams (5..2 words, lowercased, letter tokens) against the
        // vendored multi-word labels. Matched tokens are consumed so the
        // single-token pass below never re-anchors fragments of a phrase.
        let tokens = content.split(whereSeparator: { !$0.isLetter })
            .map { $0.lowercased() }
        var consumed = Set<Int>()
        var i = 0
        while i < tokens.count && facts.count < maxFacts {
            var matched = false
            var n = min(maxPhraseWords, tokens.count - i)
            while n >= 2 {
                let phrase = tokens[i..<(i + n)].joined(separator: " ")
                if let qid = QIDFacts.qid(forPhrase: phrase) {
                    for k in i..<(i + n) { consumed.insert(k) }
                    if seenValues.insert("entity:\(phrase)").inserted {
                        facts.append((label: "entity", value: phrase))
                    }
                    if facts.count < maxFacts,
                       let country = QIDFacts.countryLabel(for: qid).map(Self.grammarSafe) {
                        if seenValues.insert("place:\(phrase)").inserted,
                           facts.count < maxFacts {
                            facts.append((label: "place", value: phrase))
                        }
                        if facts.count < maxFacts,
                           seenValues.insert("country:\(country)").inserted {
                            facts.append((label: "country", value: country))
                        }
                    }
                    if facts.count < maxFacts,
                       let parent = QIDClosure.ancestors(of: qid).first,
                       let kind = QIDFacts.label(for: parent).map(Self.grammarSafe),
                       seenValues.insert("kind:\(kind)").inserted {
                        facts.append((label: "kind", value: kind))
                    }
                    i += n
                    matched = true
                    break
                }
                n -= 1
            }
            if !matched { i += 1 }
        }

        for (tokenIndex, rawToken) in content.split(whereSeparator: { !$0.isLetter }).enumerated() {
            if consumed.contains(tokenIndex) { continue }
            if facts.count >= maxFacts { break }
            let token = rawToken.lowercased()
            guard token.count >= minNounLength,
                  !stopwords.contains(token),
                  !seenNouns.contains(token),
                  LatticeLib.wordClass(token, recordNovel: false) == .noun else { continue }
            seenNouns.insert(token)

            let anchor = EideticLib.lookup(token)
            // Root-class anchors ("000" — general works) are junk facts:
            // filler tokens like "yeah" resolve there. Skip them.
            guard !anchor.code.isEmpty, anchor.code != "000" else { continue }

            if seenValues.insert("entity:\(token)").inserted {
                facts.append((label: "entity", value: token))
            }
            // Wikidata property subset (DECISION v0.2): when the anchor
            // carries a Q-ID, the vendored facts beat the FDC frame —
            // `kind` from the first taxonomic ancestor's label, `place` +
            // `country` from P17. The FDC frame label remains the `fdc`
            // fact and the kind fallback.
            var kindEmitted = false
            if let qid = anchor.wikidataQID, !qid.isEmpty {
                if facts.count < maxFacts,
                   let country = QIDFacts.countryLabel(for: qid).map(Self.grammarSafe) {
                    if seenValues.insert("place:\(token)").inserted {
                        facts.append((label: "place", value: token))
                    }
                    if facts.count < maxFacts,
                       seenValues.insert("country:\(country)").inserted {
                        facts.append((label: "country", value: country))
                    }
                }
                if facts.count < maxFacts,
                   let parent = QIDClosure.ancestors(of: qid).first,
                   let kind = QIDFacts.label(for: parent).map(Self.grammarSafe),
                   seenValues.insert("kind:\(kind)").inserted {
                    facts.append((label: "kind", value: kind))
                    kindEmitted = true
                }
            }
            if facts.count < maxFacts,
               let label = FDC.label(for: anchor.code).map(Self.grammarSafe),
               seenValues.insert("fdc:\(label)").inserted {
                facts.append((label: "fdc", value: label))
            }
            if !kindEmitted,
               facts.count < maxFacts,
               let parent = FDC.ancestors(of: anchor.code).first,
               let kind = FDC.label(for: parent).map(Self.grammarSafe),
               seenValues.insert("kind:\(kind)").inserted {
                facts.append((label: "kind", value: kind))
            }
        }

        guard !facts.isEmpty else { return "" }
        let body = facts.map { "\($0.label): \($0.value)" }.joined(separator: ", ")
        return " \(trailerOpen) \(body) \(trailerClose)"
    }
}
