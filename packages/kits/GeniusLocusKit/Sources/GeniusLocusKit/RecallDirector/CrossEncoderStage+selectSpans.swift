// CrossEncoderStage+selectSpans.swift — GeniusLocusKit
//
// Part of the retrieval-time cross-encoder stage; CrossEncoderStage.swift's
// header describes the stage.

import Foundation
import CorpusKit
import LocusKit

extension CrossEncoderStage {
    /// Up to `limit` span texts of one candidate, in the order the scorer
    /// should see them.
    ///
    /// With stored span rows and a query vector (the registered span
    /// encoder's), the rows are ranked by their int8 cosine against the
    /// query (`SpanRerankStage.dotQuery`, ties by span index) and the best
    /// `limit` are rebuilt from the content's word list by `[startWord,
    /// endWord)`. Without rows or a vector the content is windowed with the
    /// Spanner (`windowWords` / `overlapDivisor`, at most `limit` spans), so a
    /// record whose span rows have not drained yet is still scored. Empty
    /// spans are dropped; an empty content yields no spans (unscored).
    public static func selectSpans(
        content: String,
        rows: [SpanRerankVector]?,
        queryVector: [Float]?,
        limit: Int,
        windowWords: Int,
        overlapDivisor: Int
    ) -> [String] {
        guard limit > 0 else { return [] }
        let words = Spanner.words(content)
        guard !words.isEmpty else { return [] }
        func text(_ start: Int, _ end: Int) -> String? {
            let lo = max(0, min(start, words.count)), hi = max(lo, min(end, words.count))
            guard hi > lo else { return nil }
            return words[lo..<hi].joined(separator: " ")
        }
        if let rows, !rows.isEmpty, let queryVector, !queryVector.isEmpty {
            let ranked = rows
                .filter { $0.int8.count == queryVector.count }
                .map { (row: $0, cosine: SpanRerankStage.dotQuery(queryVector, q: $0.int8, scale: $0.scale)) }
                .sorted { a, b in
                    if a.cosine != b.cosine { return a.cosine > b.cosine }
                    return a.row.index < b.row.index
                }
            let texts = ranked.prefix(limit).compactMap { text($0.row.startWord, $0.row.endWord) }
            if !texts.isEmpty { return texts }
        }
        return Spanner.spans(wordCount: words.count, windowWords: windowWords,
                             overlapDivisor: overlapDivisor, maxSpans: limit)
            .prefix(limit)
            .compactMap { text($0.start, $0.end) }
    }
}
