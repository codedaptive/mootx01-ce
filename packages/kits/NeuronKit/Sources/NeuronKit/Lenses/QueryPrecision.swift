import Foundation

// Query precision — the discriminative re-rank signal (the precision step
// of PreciseRecall, CognitionKit). A coarse hybrid grab (BM25 + vector)
// keeps recall high but cannot tell near-duplicates apart: "the indemnity
// was 46 million marks" and "the indemnity was 11 million marks" share
// almost every shingle, so character-shingle similarity ranks them
// interchangeably. The piece that separates them is the DISTINCTIVE
// token — the number, the proper noun — that the query names and only one
// candidate contains.
//
// `queryPrecision` composes two pure, deterministic signals into one
// score in [0, 1]:
//   1. `contentMatch` — the fraction of the query's non-stopword content
//      tokens that appear in the candidate. The lead signal: content words
//      ("reserve", "value") discriminate look-alikes that share an entity
//      but differ in attribute.
//   2. a bounded DISTINCTIVE-token bonus — of the query's distinctive
//      tokens (numbers and capitalised / mixed-case proper nouns), the
//      fraction present in the candidate scaled by `distinctiveBonus`.
//      A tie-breaker for the case where the query names a specific figure
//      ("46 million") and two candidates otherwise tie on content words.
//
// Owns no SubstrateML gate — this is pure text math, like
// `shingleSimilarity`. Total: every input yields a finite score; empty
// query or empty candidate yields 0. Deterministic: no locale-sensitive
// transform beyond `lowercased()` (ASCII-folded, as the conformance vectors
// require), no clock, no RNG.
// CognitionKit sequences it (recall the pool, then rank by this).

extension NeuronKit {

    /// Precision of `candidate` as an answer to `query`, in `[0, 1]`.
    ///
    /// The discrimination problem the coarse hybrid grab cannot solve: a
    /// query names an ENTITY and an ATTRIBUTE ("the reserve value of Mirelle
    /// Station"); the near-duplicate distractors all share the entity and
    /// differ only in the attribute they report ("Mirelle Station operates a
    /// fleet…", "…was chartered…"). The proper noun is therefore NOT the
    /// discriminator — it is present in every look-alike. The discriminator
    /// is the ATTRIBUTE content word ("reserve", "value") that the true
    /// answer carries and the distractors do not.
    ///
    /// So the lead signal is `contentMatch`: the fraction of the query's
    /// CONTENT words (non-stopword, non-question-word) that appear in the
    /// candidate. On top of that, matched DISTINCTIVE tokens (numbers and
    /// proper nouns the query actually names) add a bounded BONUS — this is
    /// the tie-breaker for the case where the query DOES carry the figure
    /// ("…was 46 million marks") and two candidates otherwise tie. The
    /// distinctive term is a bonus, never the lead weight, precisely because
    /// in entity/attribute queries the proper noun does not discriminate.
    ///
    /// score = clamp(contentMatch + `distinctiveBonus` · distinctiveRate).
    /// Pure, total, deterministic; returns 0 when either side is empty.
    ///
    /// - Parameters:
    ///   - query: the search query text.
    ///   - candidate: the candidate memory's content.
    ///   - distinctiveBonus: the maximum additive bonus a full
    ///     distinctive-token match contributes (default 0.25). Clamped to
    ///     `[0, 1]`; the final score is clamped to `[0, 1]`.
    /// - Returns: a precision score in `[0, 1]`; higher is a better, more
    ///   specific match. Returns 0 when either side is empty.
    public static func queryPrecision(
        query: String,
        candidate: String,
        distinctiveBonus: Float = 0.25
    ) -> Float {
        let bonus = min(max(distinctiveBonus, 0), 1)
        let candidateTokens = Set(wordTokens(candidate))
        let queryTokens = wordTokens(query)
        guard !queryTokens.isEmpty, !candidateTokens.isEmpty else { return 0 }

        // 1. LEAD SIGNAL — content-word match rate. Drop stopwords and
        //    question words from the query so the entity + attribute words
        //    drive the score; the fraction of those present in the candidate
        //    is the discriminator (the true answer carries the attribute
        //    word, the distractors do not). If the query is all stopwords
        //    (degenerate), fall back to the full token set so the signal is
        //    never undefined.
        let contentQuery = queryTokens.filter { !Self.stopwords.contains($0) }
        let effectiveQuery = contentQuery.isEmpty ? queryTokens : contentQuery
        let matchedContent = Set(effectiveQuery).filter { candidateTokens.contains($0) }.count
        let contentMatch = Float(matchedContent) / Float(Set(effectiveQuery).count)

        // 2. BONUS — distinctive-token match rate. Of the query's numbers and
        //    proper nouns, the fraction present in the candidate, scaled by
        //    `bonus`. When the query names no distinctive token, the bonus is
        //    0 (not undefined) and the score is the content match alone.
        let distinctive = distinctiveTokens(query)
        let distinctiveRate: Float
        if distinctive.isEmpty {
            distinctiveRate = 0
        } else {
            let matched = distinctive.filter { candidateTokens.contains($0) }.count
            distinctiveRate = Float(matched) / Float(distinctive.count)
        }

        return min(contentMatch + bonus * distinctiveRate, 1)
    }
}
