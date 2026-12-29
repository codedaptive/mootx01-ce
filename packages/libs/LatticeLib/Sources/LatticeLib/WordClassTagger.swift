// WordClassTagger.swift
//
// The public Step 1 entry point: LatticeLib.wordClass(_:) classifies a
// single token as .noun, .verb, or .other (cookbook §2.1, canonical
// §3 Step 1). Implemented as an extension on the `LatticeLib` enum.
//
// Two tiers, per the encoder contract:
//   1. Fast path — static-table membership (constant time, no tagger).
//   2. Novel-token fallback — the deterministic HMM/Viterbi tagger
//      (`HMMTagger.tag`) on ALL platforms, including Apple. The HMM
//      is integer-scored and byte-identical across
//      ports (cookbook §2.2, §8). This is the cross-port conformance
//      baseline.
//
// NLTagger is the opt-in Apple-only path: it is only invoked when the
// estate is explicitly configured with `NovelTokenTaggerChoice.nlTagger`
// and the caller threads that choice via the `wordClass(_:tagger:)`
// overload. The no-tagger-choice overload `wordClass(_:)` ALWAYS uses
// HMM, regardless of platform. Every port yields the
// bit-identical UDC classification for every call that goes through the
// default path (FDC runtime, build-time tooling, or any call site
// without a concrete estate tagger preference).
//
// Step 1 operates on the raw lowercased token. It does NOT lemmatize:
// lemmatization is Step 2 (cookbook §2.1 step 1 vs §3.2).

import Foundation

public extension LatticeLib {

    /// Classifies a single token under FDC encoder Step 1.
    ///
    /// Lowercases the token, then takes the fast path: a token present
    /// in the LIVE word-class table snapshot resolves in constant time
    /// with no tagger invoked (cookbook §2.1). The verb set is checked
    /// before the noun set, so a token listed under both resolves to
    /// `.verb`. A token absent from the table is
    /// classified via the deterministic HMM/Viterbi tagger (the
    /// cross-port baseline); an empty token is `.other`.
    ///
    /// HMM is the default for novel tokens on ALL platforms, including
    /// Apple. NLTagger is opt-in only: pass `taggerChoice: .nlTagger`
    /// to the estate-choice overload `wordClass(_:tagger:)` when the
    /// estate is configured for it. This ensures bit-identical output
    /// across ports on every call site that does not
    /// have an estate-level override.
    ///
    /// Reads the table through `WordClassTableCache` (the process-wide
    /// LIVE-SWAPPABLE holder, cookbook §1.3/§2.2): a token merged into the
    /// writable artifact by `PoolReducer.reduce` and swapped in via
    /// `WordClassTableCache.swap`/`reloadFromPrecedence` is classified
    /// from the table on the VERY NEXT call — in-session, no process
    /// restart.
    ///
    /// Deterministic given (input, table-version): for a fixed table
    /// version the same token yields the same `WordClass` on every
    /// platform on every call to this overload (HMM is cross-platform).
    ///
    /// - Parameter token: a single raw token (not a phrase). Callers
    ///   with a phrase tokenize first via `Tokenizer`.
    /// - Returns: the token's `WordClass`.
    static func wordClass(_ token: String) -> WordClass {
        let lowered = token.lowercased()

        // An empty (or whitespace-only lowercased) token is never a
        // noun or verb; short-circuit to .other so the tagger is not
        // invoked on empty input.
        if lowered.isEmpty {
            return .other
        }

        // Fast path: static-table membership. Verb set first, then
        // noun set (cookbook §2.1 ordering).
        if WordClassTableCache.verbSet.contains(lowered) {
            return .verb
        }
        if WordClassTableCache.nounSet.contains(lowered) {
            return .noun
        }

        // Novel token: always HMM (the cross-port baseline). NLTagger
        // is only reached via the explicit tagger-choice overload.
        return tagNovelToken(lowered)
    }

    /// Classifies a single token under FDC encoder Step 1, with explicit
    /// control over whether a novel-token result is accumulated into the shared
    /// pool cache.
    ///
    /// Identical fast-path logic to the parameterless `wordClass(_:)`: the
    /// static word-class table is checked first (verb before noun), and only
    /// tokens absent from the table reach the HMM tagger. The `recordNovel`
    /// parameter controls ONLY the novel-token side effect, not the tag result.
    ///
    /// Pass `recordNovel: false` when the calling context must not leak token
    /// text to the pool pipeline — for example, when classifying user-memory
    /// content via the FDC anchor-encode seam (capture path). The tag result is
    /// IDENTICAL regardless of this flag; only pool accumulation is suppressed.
    ///
    /// This is the no-tagger-choice counterpart to
    /// `wordClass(_:tagger:recordNovel:)`. The FDC runtime encode path
    /// (BagBuilder → FDCMatcher → EideticLib → GLK capture seam) uses HMM
    /// implicitly and goes through this overload, so this is the seam that
    /// suppresses pool recording for private memory content.
    ///
    /// - Parameters:
    ///   - token: a single raw token (not a phrase).
    ///   - recordNovel: if `false`, novel-token results are NOT recorded into
    ///     the shared pool cache. Table-resident tokens are unaffected (they
    ///     are never recorded regardless).
    /// - Returns: the token's `WordClass`.
    static func wordClass(_ token: String, recordNovel: Bool) -> WordClass {
        let lowered = token.lowercased()
        if lowered.isEmpty { return .other }
        if WordClassTableCache.verbSet.contains(lowered) { return .verb }
        if WordClassTableCache.nounSet.contains(lowered) { return .noun }
        // Novel token: always HMM (the cross-port baseline). Recording controlled
        // by caller so user-memory content tokens never leak to the pool pipeline.
        return tagNovelToken(lowered, recordNovel: recordNovel)
    }
}
