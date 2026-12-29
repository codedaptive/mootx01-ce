import Foundation
import CorpusKit
#if canImport(NaturalLanguage)
import NaturalLanguage
#endif
import EideticLib
import LatticeLib

extension EnrichmentStage {

    // MARK: - Schema 19: ssc_facts column writer

    /// Returns a bare comma-separated pair list suitable for the `drawers.ssc_facts`
    /// column (schema 19), or `nil` when no facts could be derived.
    ///
    /// Output format: `"entity: louvre, place: paris"` — no grammar-v1 delimiters
    /// (`(*[ ]*)` are NOT written here; those belong to `trailer(forContent:)` only).
    ///
    /// Primary path: NLTagger `.nameType` (people, places, organisations) supplies
    /// the entities on Apple platforms. The HMM word-class path runs when
    /// NaturalLanguage is not available to the build and when NLTagger finds no
    /// named entity. The per-platform split is defined by GENIUSLOCUSKIT_SPEC,
    /// "ssc_facts generation per port".
    /// The word-class path honours proper-noun preference (capital first letter in
    /// source text): capitalised tokens rank before lowercase nouns of equal
    /// derivation order.
    ///
    /// Stop list applied: `stopwords` blocks function words and evaluative adjectives
    /// (`good`, `great`, `nice`, `sounds`, `plan`, `time`, `new`).
    public static func facts(forContent content: String) -> String? {
        var pairs: [(label: String, value: String)] = []
        var seenValues = Set<String>()

        #if canImport(NaturalLanguage)
        // NLTagger NER primary path (Swift only). Maps NL tag schemes to fact labels.
        // This path runs on macOS 15+ / iOS 18+ where NaturalLanguage is always available.
        let tagger = NLTagger(tagSchemes: [.nameType])
        tagger.string = content
        let options: NLTagger.Options = [.omitWhitespace, .omitPunctuation, .joinNames]
        tagger.enumerateTags(in: content.startIndex..<content.endIndex, unit: .word,
                             scheme: .nameType, options: options) { tag, range in
            guard let tag else { return true }
            let token = String(content[range]).trimmingCharacters(in: .whitespaces)
            guard token.count >= minNounLength else { return true }
            let lower = token.lowercased()
            guard !stopwords.contains(lower) else { return true }
            let label: String
            switch tag {
            case .personalName:  label = "entity"
            case .placeName:     label = "place"
            case .organizationName: label = "entity"
            default: return true
            }
            if seenValues.insert("\(label):\(lower)").inserted {
                pairs.append((label: label, value: lower))
            }
            return pairs.count < maxFacts
        }
        #endif

        // HMM word-class path: the only path in a build without NaturalLanguage,
        // and the fallback when NLTagger found no named entity (`pairs.isEmpty`).
        if pairs.isEmpty {
            let tokens = content.split(whereSeparator: { !$0.isLetter })
            var indexedTokens: [(lower: String, isCapital: Bool)] = tokens.map {
                (lower: $0.lowercased(), isCapital: $0.first?.isUppercase == true)
            }
            // Proper-noun preference: re-order so capitalised tokens are visited first
            // within the single-token pass below (multi-word phrases are already greedy).
            let capitalised = indexedTokens.filter(\.isCapital)
            let remaining = indexedTokens.filter { !$0.isCapital }
            indexedTokens = capitalised + remaining

            for indexed in indexedTokens {
                if pairs.count >= maxFacts { break }
                let token = indexed.lower
                guard token.count >= minNounLength,
                      !stopwords.contains(token),
                      !seenValues.contains("entity:\(token)"),
                      LatticeLib.wordClass(token, recordNovel: false) == .noun else { continue }
                let anchor = EideticLib.lookup(token)
                guard !anchor.code.isEmpty, anchor.code != "000" else { continue }
                if seenValues.insert("entity:\(token)").inserted {
                    pairs.append((label: "entity", value: token))
                }
                if pairs.count < maxFacts,
                   let qid = anchor.wikidataQID, !qid.isEmpty {
                    if let country = QIDFacts.countryLabel(for: qid).map(Self.grammarSafe) {
                        if seenValues.insert("place:\(token)").inserted {
                            pairs.append((label: "place", value: token))
                        }
                        if pairs.count < maxFacts,
                           seenValues.insert("country:\(country)").inserted {
                            pairs.append((label: "country", value: country))
                        }
                    }
                }
            }
        }

        guard !pairs.isEmpty else { return nil }
        return pairs.map { "\($0.label): \($0.value)" }.joined(separator: ", ")
    }
}
