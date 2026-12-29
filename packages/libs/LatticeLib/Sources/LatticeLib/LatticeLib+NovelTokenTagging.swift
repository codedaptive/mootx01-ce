// LatticeLib+NovelTokenTagging.swift
//
// Novel-token tagging for `wordClass` (WordClassTagger.swift).
// Over 150 lines: the four `tagNovelToken` overloads share the private
// `hmmViterbiTag` and `appleLexicalClass`.

import Foundation

#if canImport(NaturalLanguage)
import NaturalLanguage
#endif

public extension LatticeLib {

    /// Tags a novel (non-table) token via the deterministic HMM/Viterbi
    /// tagger, with explicit recording control.
    ///
    /// When `recordNovel: true`, records the result into `sharedNovelCache`
    /// (full path — identical to `tagNovelToken(_:)`). When `recordNovel: false`,
    /// skips `sharedNovelCache.record` so no pool accumulation occurs. The
    /// tag result is byte-identical in both cases — only the side effect differs.
    ///
    /// This is the no-tagger-choice counterpart to
    /// `tagNovelToken(_:tagger:recordNovel:)`. Used by the FDC anchor-encode
    /// path (via `wordClass(_:recordNovel:)`) to suppress recording of
    /// user-memory content tokens during classification.
    ///
    /// Internal so tests can exercise it directly under `@testable import`.
    internal static func tagNovelToken(_ lowered: String, recordNovel: Bool) -> WordClass {
        let tagged = hmmViterbiTag(lowered)
        // Suppress pool accumulation when the caller is processing private content
        // (e.g. the FDC anchor-encode path at GLK capture time). The tag result
        // is always the same; only the sharedNovelCache.record side effect is gated.
        if recordNovel {
            sharedNovelCache.record(token: lowered, wordClass: tagged)
        }
        return tagged
    }

    /// Tags a novel (non-table) token via the deterministic HMM/Viterbi
    /// tagger and records the result into the shared pool cache (cookbook §2.2).
    ///
    /// HMM is the default on ALL platforms, including Apple. NLTagger is the
    /// opt-in Apple-only path activated only when the estate is configured with
    /// `NovelTokenTaggerChoice.nlTagger`; that choice is threaded explicitly via
    /// `tagNovelToken(_:tagger:)`. Calling this no-choice overload always
    /// produces the deterministic HMM result on every platform.
    ///
    /// Internal so tests can exercise it directly under `@testable import`.
    internal static func tagNovelToken(_ lowered: String) -> WordClass {
        // Always HMM: the cross-port conformance baseline. NLTagger is
        // opt-in only via the tagger-choice overload below.
        let tagged = hmmViterbiTag(lowered)

        // Fire-and-forget accumulation toward the 50-entry pool
        // submission. Does not affect the returned WordClass.
        sharedNovelCache.record(token: lowered, wordClass: tagged)
        return tagged
    }

    /// Tags a novel (non-table) token using the specified tagger choice and
    /// records the result into the shared pool cache.
    ///
    /// Dispatch rules:
    ///   - `.hmm` → always uses the deterministic HMM/Viterbi tagger,
    ///     regardless of platform. This is the cross-port conformance path.
    ///   - `.nlTagger` on Apple → uses `NLTagger` with `.lexicalClass`,
    ///     gated by `taggerEnabled` (min_os_version guard). Falls through
    ///     to `.other` when the gate fails (fail-closed).
    ///   - `.nlTagger` on non-Apple → NaturalLanguage is unavailable;
    ///     the HMM is used instead. This case should not be reachable in
    ///     production (PersistenceKit rejects `.nlTagger` on non-Apple
    ///     platforms), but the non-Apple build must still compile and behave correctly.
    ///
    /// Internal so tests can exercise it directly under `@testable import`.
    internal static func tagNovelToken(_ lowered: String, tagger: NovelTokenTaggerChoice) -> WordClass {
        let tagged: WordClass
        switch tagger {
        case .hmm:
            // Deterministic HMM/Viterbi — the cross-port baseline.
            tagged = hmmViterbiTag(lowered)
        case .nlTagger:
            #if canImport(NaturalLanguage)
            // Apple NLTagger path, gated by the table's pinned min_os_version.
            let minOS = WordClassTableCache.table?.minOSVersion ?? ""
            guard taggerEnabled(
                osVersion: ProcessInfo.processInfo.operatingSystemVersion,
                minOSVersion: minOS
            ) else {
                // OS below the pinned NLTagger version: return .other, no recording.
                return .other
            }
            tagged = appleLexicalClass(lowered)
            #else
            // NLTagger requested but NaturalLanguage is absent (non-Apple build).
            // Fall back to HMM: this call site should not be reachable in production
            // (configuration rejects NlTagger on non-Apple platforms), but the
            // build must be correct on all platforms.
            tagged = hmmViterbiTag(lowered)
            #endif
        }

        // Fire-and-forget accumulation toward the pool submission.
        sharedNovelCache.record(token: lowered, wordClass: tagged)
        return tagged
    }

    /// Tags a novel (non-table) token using the specified tagger choice, with
    /// optional pool recording. This is the implementation backing the
    /// `recordNovel` public overload; the `recordNovel: true` path delegates
    /// to `tagNovelToken(_:tagger:)` so recording behaviour is defined in one
    /// place.
    ///
    /// Internal so tests can exercise it directly under `@testable import`.
    internal static func tagNovelToken(
        _ lowered: String,
        tagger: NovelTokenTaggerChoice,
        recordNovel: Bool
    ) -> WordClass {
        if recordNovel {
            // Full path: tag + record. Delegates to the existing overload so
            // there is exactly one place that calls sharedNovelCache.record
            // for the recording case.
            return tagNovelToken(lowered, tagger: tagger)
        }
        // Non-recording path: compute the tag via the same tagger engine but
        // skip pool accumulation. The tag result is byte-identical to the
        // recording path — only the side effect is suppressed.
        switch tagger {
        case .hmm:
            return hmmViterbiTag(lowered)
        case .nlTagger:
            #if canImport(NaturalLanguage)
            let minOS = WordClassTableCache.table?.minOSVersion ?? ""
            guard taggerEnabled(
                osVersion: ProcessInfo.processInfo.operatingSystemVersion,
                minOSVersion: minOS
            ) else {
                return .other
            }
            return appleLexicalClass(lowered)
            #else
            return hmmViterbiTag(lowered)
            #endif
        }
    }

    /// HMM/Viterbi tagger — always available on all platforms.
    ///
    /// Delegates to `HMMTagger.tag`: a deterministic 3-state HMM
    /// (noun/verb/other) decoded with integer Viterbi over a small
    /// morphological observation alphabet. Weights are trained on MASC 3.0.0
    /// Penn Treebank constituency data and loaded from the frozen checked-in
    /// artifact `Resources/HMMTaggerModel.json` (hmm-viterbi-3, CC BY 3.0 US,
    /// the HMM-training ETL (EE build tooling)). Both ports read the SAME JSON
    /// artifact, so the result is byte-identical across ports; it is NOT
    /// required to match Apple's NLTagger output.
    ///
    /// Available on ALL platforms (not gated by `canImport(NaturalLanguage)`):
    /// it is the cross-port baseline, the default tagger for `.hmm` estates,
    /// and the tagger always used by `tagNovelToken(_:)` on every platform.
    /// The estate-choice overload `tagNovelToken(_:tagger:)` dispatches here
    /// for `.hmm` regardless of platform.
    private static func hmmViterbiTag(_ lowered: String) -> WordClass {
        return HMMTagger.tag(lowered)
    }

    #if canImport(NaturalLanguage)
    /// Apple lexical-class tagging for a single word via `NLTagger`.
    /// Maps `.noun`→`.noun`, `.verb`→`.verb`, everything else
    /// (preposition, determiner, adjective, punctuation, …)→`.other`.
    private static func appleLexicalClass(_ token: String) -> WordClass {
        let tagger = NLTagger(tagSchemes: [.lexicalClass])
        tagger.string = token
        let (tag, _) = tagger.tag(
            at: token.startIndex,
            unit: .word,
            scheme: .lexicalClass
        )
        switch tag {
        case .some(.noun):
            return .noun
        case .some(.verb):
            return .verb
        default:
            return .other
        }
    }
    #endif
}
