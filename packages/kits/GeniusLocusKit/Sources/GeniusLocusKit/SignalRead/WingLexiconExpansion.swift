import CorpusKit
import Foundation
import SubstrateML

public enum WingLexiconExpansion {
    /// The only query-side change is a bounded addition to the sparse query.
    /// A zero allowance returns the query byte-for-byte.
    public static func expand(query: String, neighbours: [String: [PPMINeighbour]],
                              generation: String?, maxTerms: Int = 0,
                              maxUTF8Bytes: Int = 256) -> WingExpandedQuery {
        guard maxTerms > 0, maxUTF8Bytes > query.utf8.count, generation != nil else {
            return WingExpandedQuery(text: query, addedTerms: [], generation: nil)
        }
        let seeds = defaultKeywordTokens(query)
        let existing = Set(seeds)
        var best: [String: Double] = [:]
        for seed in Set(seeds).sorted() {
            for neighbour in neighbours[seed] ?? [] where neighbour.score.isFinite && neighbour.score > 0 {
                let term = neighbour.termID
                guard !existing.contains(term), defaultKeywordTokens(term) == [term] else { continue }
                best[term] = max(best[term] ?? 0, neighbour.score)
            }
        }
        let ordered = best.keys.sorted {
            if best[$0]! != best[$1]! { return best[$0]! > best[$1]! }
            return $0 < $1
        }
        var text = query
        var added: [String] = []
        for term in ordered {
            guard added.count < min(maxTerms, 32) else { break }
            let separator = text.isEmpty ? "" : " "
            guard text.utf8.count + separator.utf8.count + term.utf8.count <= maxUTF8Bytes else { continue }
            text += separator + term
            added.append(term)
        }
        return WingExpandedQuery(text: text, addedTerms: added,
                                 generation: added.isEmpty ? nil : generation)
    }
}
