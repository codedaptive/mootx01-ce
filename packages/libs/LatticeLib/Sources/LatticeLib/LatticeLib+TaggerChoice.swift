// LatticeLib+TaggerChoice.swift
//
// The estate-tagger-choice overloads of `wordClass` and the NLTagger OS gate
// (WordClassTagger.swift).

import Foundation

public extension LatticeLib {

    /// Whether the platform `NLTagger` may run, given the running OS
    /// version and the table's pinned `min_os_version` (cookbook
    /// §1.3, §2.2). The static table is seeded from a specific
    /// NLTagger version; a build/runtime on an OS below that version
    /// must not invoke an older, differently-behaving tagger.
    ///
    /// This gate applies only to the explicit `.nlTagger` choice in
    /// the tagger-choice overload. The default `wordClass(_:)` path
    /// always falls through to the deterministic HMM for novel tokens
    /// and does not consult this flag.
    ///
    /// Pure and total over its inputs so the gate is unit-testable
    /// without an actual old OS. A `minOSVersion` that does not parse
    /// as `major[.minor]` disables the tagger (fail closed).
    static func taggerEnabled(
        osVersion: OperatingSystemVersion,
        minOSVersion: String
    ) -> Bool {
        let parts = minOSVersion
            .split(separator: ".", omittingEmptySubsequences: false)
            .map { Int($0) }
        guard let first = parts.first, let major = first else {
            // Unparseable min version: fail closed, table only.
            return false
        }
        let minor = parts.count > 1 ? (parts[1] ?? 0) : 0
        if osVersion.majorVersion != major {
            return osVersion.majorVersion > major
        }
        return osVersion.minorVersion >= minor
    }

    // MARK: - Estate-tagger-choice overloads (Layer-2a)

    /// Classifies a single token under FDC encoder Step 1, dispatching the
    /// novel-token fallback path according to the estate's configured
    /// `NovelTokenTaggerChoice`.
    ///
    /// Identical fast-path logic to the parameterless `wordClass(_:)`: the
    /// static word-class table is checked first (verb before noun), and only
    /// tokens absent from the table reach the tagger. The `tagger` parameter
    /// controls ONLY the novel-token fallback, not the table lookup.
    ///
    /// Use this overload when you have a concrete estate tagger choice to
    /// thread through from `EstateConfiguration.novelTokenTagger` (bridged to
    /// the LatticeLib `NovelTokenTaggerChoice` by the consumer). Use the
    /// parameterless overload when no estate context is available (e.g.
    /// build-time editorial tooling).
    ///
    /// - Parameters:
    ///   - token: a single raw token (not a phrase).
    ///   - tagger: which novel-token tagger engine to invoke on a table miss.
    /// - Returns: the token's `WordClass`.
    static func wordClass(_ token: String, tagger: NovelTokenTaggerChoice) -> WordClass {
        let lowered = token.lowercased()

        if lowered.isEmpty {
            return .other
        }

        if WordClassTableCache.verbSet.contains(lowered) {
            return .verb
        }
        if WordClassTableCache.nounSet.contains(lowered) {
            return .noun
        }

        return tagNovelToken(lowered, tagger: tagger)
    }

    /// Classifies a single token under FDC encoder Step 1, dispatching the
    /// novel-token fallback path according to the estate's configured
    /// `NovelTokenTaggerChoice`, with explicit control over whether the novel
    /// token result is accumulated into the shared pool cache.
    ///
    /// Identical fast-path logic to `wordClass(_:tagger:)`: the static
    /// word-class table is checked first (verb before noun), and only tokens
    /// absent from the table reach the tagger. The `tagger` parameter controls
    /// the novel-token fallback engine; `recordNovel` controls whether the
    /// result is recorded into `sharedNovelCache` for eventual pool submission.
    ///
    /// Pass `recordNovel: false` when the calling context must not leak token
    /// text to the pool pipeline — for example, when classifying content that
    /// is private to an estate and subject to the estate's own
    /// encryption/audit controls (the distillation extractor use case). The
    /// tag result is IDENTICAL regardless of this flag; only the side effect
    /// (pool accumulation) is suppressed.
    ///
    /// The default (`recordNovel: true`) preserves the existing behaviour of
    /// `wordClass(_:tagger:)` so all other call sites are unaffected.
    ///
    /// - Parameters:
    ///   - token: a single raw token (not a phrase).
    ///   - tagger: which novel-token tagger engine to invoke on a table miss.
    ///   - recordNovel: if `false`, novel-token results are NOT recorded into
    ///     the shared pool cache. Table-resident tokens are unaffected (they
    ///     are never recorded regardless).
    /// - Returns: the token's `WordClass`.
    static func wordClass(
        _ token: String,
        tagger: NovelTokenTaggerChoice,
        recordNovel: Bool
    ) -> WordClass {
        let lowered = token.lowercased()

        if lowered.isEmpty {
            return .other
        }

        // Fast path: table-resident tokens resolve without tagger or recording.
        if WordClassTableCache.verbSet.contains(lowered) {
            return .verb
        }
        if WordClassTableCache.nounSet.contains(lowered) {
            return .noun
        }

        // Novel token: classify via the requested tagger engine. Recording into
        // the pool cache is conditional on `recordNovel` — callers that process
        // private/sensitive content (e.g. the distillation feature extractor)
        // pass `false` so memory-drawer text never reaches the pool pipeline.
        return tagNovelToken(lowered, tagger: tagger, recordNovel: recordNovel)
    }
}
