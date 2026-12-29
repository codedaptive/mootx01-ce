// LatticeLib+NovelCache.swift
//
// The shared novel-token cache and its pool stamp (WordClassTagger.swift).

import Foundation

public extension LatticeLib {

    /// The process-wide novel-token accumulation cache wired into the
    /// fallback path (cookbook §2.2). `makeNovelCache` pins its stamp to the
    /// bundled table version, independent of the live table, alongside the
    /// platform string and tagger version.
    ///
    /// Pool submission is opt-in: the real file-writing submitter
    /// (`NovelPoolSubmitter.makeDefault(now:)`) is used ONLY when the
    /// `LATTICE_POOL_DIR` environment variable is set to a non-empty
    /// path. Without that opt-in the submitter is a no-op so novel
    /// tokens are never written in plaintext to the Application Support
    /// directory by default. Callers that want the real pool behaviour
    /// must set `LATTICE_POOL_DIR` before `sharedNovelCache` is first
    /// accessed (typically at process start), or supply their own
    /// submitter via `NovelTokenCache.init`.
    internal static let sharedNovelCache: NovelTokenCache = {
        // Gate the real submitter on LATTICE_POOL_DIR being explicitly set.
        // Failing open (writing plaintext tokens to the default Application
        // Support path) leaks user text to disk in deployments that never
        // configured a pool endpoint. The no-op is the safe default; the
        // real submitter is the opt-in.
        let envDir = ProcessInfo.processInfo.environment["LATTICE_POOL_DIR"]
        let submitter: NovelTokenCache.Submitter
        if let dir = envDir, !dir.isEmpty {
            // Composition root supplies the wall clock for the pool-name prefix.
            submitter = NovelPoolSubmitter.makeDefault(now: { Date() })
        } else {
            submitter = { _ in }
        }
        return makeNovelCache(submitter: submitter)
    }()

    /// Creates a cache stamped with the bundled version, independent of live table swaps.
    internal static func makeNovelCache(
        submitter: @escaping NovelTokenCache.Submitter
    ) -> NovelTokenCache {
        NovelTokenCache(
            tableVersion: WordClassTable.bundledTableVersion,
            platform: currentPlatform,
            taggerVersion: currentTaggerVersion,
            submitter: submitter
        )
    }

    /// The platform string for the pool wire format (cookbook §2.3):
    /// `"apple"` where `NaturalLanguage` is available, else `"other"`.
    /// This records the hardware/OS platform for provenance; it does
    /// NOT imply NLTagger is the active tagger (HMM is the default on
    /// all platforms, including Apple).
    internal static var currentPlatform: String {
        #if canImport(NaturalLanguage)
        return "apple"
        #else
        return "other"
        #endif
    }

    /// The tagger version string for the pool wire format (cookbook §2.3).
    ///
    /// The default novel-token path uses the deterministic HMM/Viterbi
    /// tagger on ALL platforms — so the pool entries written by the default
    /// cache carry the HMM artifact version everywhere.
    ///
    /// hmm-viterbi-3: trained on MASC 3.0.0 Penn Treebank constituency
    /// data, estimated from rare (hapax) words so the unknown-word prior
    /// is content-noun-dominant.
    internal static var currentTaggerVersion: String {
        // HMM is the default on all platforms — no platform branch needed.
        return "hmm-viterbi-3"
    }
}
