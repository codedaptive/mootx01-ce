// HMMTagger+Observation.swift
//
// The morphological observation alphabet and the token-to-observation map
// the HMM tagger decodes over (HMMTagger.swift).

extension HMMTagger {
    /// The morphological observation alphabet. Each token maps to exactly
    /// one observation via `observe`. The alphabet is small and closed so
    /// the emission table is a fixed matrix.
    enum Obs: Int, CaseIterable {
        case nonAlpha      = 0  // contains a non-letter (digit, symbol)
        case suffixIng     = 1  // ...ing
        case suffixEd      = 2  // ...ed
        case suffixIzeIse  = 3  // ...ize / ...ise
        case suffixAte     = 4  // ...ate
        case suffixTion    = 5  // ...tion / ...sion
        case suffixNess    = 6  // ...ness
        case suffixMent    = 7  // ...ment
        case suffixItyTy   = 8  // ...ity / ...ty
        case suffixErOrAr  = 9  // ...er / ...or / ...ar
        case suffixLy      = 10 // ...ly  (adverb-ish → other)
        case plain         = 11 // none of the above
    }

    /// Maps a token to its single morphological observation. Checked in a
    /// fixed priority order: a non-alphabetic shape first (it dominates),
    /// then the longest/most-specific suffixes before shorter ones so that,
    /// e.g., "-tion" wins over "-on" and "-ization" routes via "-tion".
    ///
    /// The order here is part of the cross-port contract: both ports apply the
    /// identical sequence of checks. The ETL script also replicates this
    /// order exactly when computing emission counts from the training corpus.
    static func observe(_ token: String) -> Obs {
        // Non-alphabetic shape: any scalar that is not an ASCII/Unicode
        // letter routes to `nonAlpha`. Checked first because a digit or
        // symbol overrides any coincidental suffix match.
        if token.isEmpty || token.contains(where: { !$0.isLetter }) {
            return .nonAlpha
        }
        // Suffix checks, most specific first (the ETL script uses the same order).
        if token.hasSuffix("ing") { return .suffixIng }
        if token.hasSuffix("tion") || token.hasSuffix("sion") { return .suffixTion }
        if token.hasSuffix("ness") { return .suffixNess }
        if token.hasSuffix("ment") { return .suffixMent }
        if token.hasSuffix("ize") || token.hasSuffix("ise") { return .suffixIzeIse }
        if token.hasSuffix("ate") { return .suffixAte }
        if token.hasSuffix("ity") || token.hasSuffix("ty") { return .suffixItyTy }
        if token.hasSuffix("ed") { return .suffixEd }
        if token.hasSuffix("ly") { return .suffixLy }
        if token.hasSuffix("er") || token.hasSuffix("or") || token.hasSuffix("ar") {
            return .suffixErOrAr
        }
        return .plain
    }
}
