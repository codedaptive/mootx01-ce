// FDC+Bundle.swift
//
// Builds the runtime bundle `FDC.bundle` holds (FDCRuntime.swift).

import Foundation

extension FDC {
    /// The loaded runtime bundle: the matcher, the semantic ranker, the FDC
    /// frame (for label lookup), and the signatures and lexicon versions.
    internal typealias RuntimeBundle = (
        matcher: FDCMatcher,
        semanticRanker: FDCSemanticRanker,
        frame: FDCFrame,
        version: String,
        lexiconVersion: String
    )

    /// Builds the runtime bundle from the shipped resources in three steps: P0
    /// (decode) reads the resource files, P1 (flatten) turns the decoded
    /// signatures into matcher inputs, then the matcher build runs. Its M1..M6
    /// phases are documented on `FDCMatcher`. Internal so the build bench can time
    /// the whole first load; production reads the cached `bundle`.
    internal static func makeBundle() -> RuntimeBundle? {
        guard let lexicon = decodeLexicon(),
              let frame = decodeFrame(),
              let sigs = decodeSignatures(),
              let semanticRanker = decodeSemanticRanker() else { return nil }
        let flat = flattenSignatures(sigs)
        // The runtime uses `.idf` scoring: IDF-weighting the
        // overlap — penalizing concept terms common across many signatures,
        // rewarding distinctive ones — improves within-region code selection
        // over raw overlap. The matcher default stays `.raw`; the runtime opts
        // in here.
        let m = FDCMatcher(lexicon: lexicon, frame: frame, signatures: flat.terms,
                           sourceSignatures: flat.sources,
                           stopThreshold: stopThreshold, scoreMode: .idf,
                           useHierarchicalResolution: true,
                           semanticRanker: semanticRanker)
        return (m, semanticRanker, frame, sigs.version, lexicon.version)
    }

    // MARK: - Bundle phases (P0 decode, P1 flatten)
    //
    // `internal` so FDCBuildBenchTests can time each one on the real resources.

    /// P0 — decode `Lexicon.json`.
    internal static func decodeLexicon() -> CanonicalizationLexicon? {
        load("Lexicon")
    }

    /// P0 — decode `FDCFrame.json`.
    internal static func decodeFrame() -> FDCFrame? {
        load("FDCFrame")
    }

    /// P0 — decode `FDCSignatures.json`.
    internal static func decodeSignatures() -> SignaturesFile? {
        load("FDCSignatures")
    }

    /// P0 — load the semantic ranker from its metadata JSON and model binary.
    internal static func decodeSemanticRanker() -> FDCSemanticRanker? {
        guard let semanticMetadata = loadData("FDCSemanticRanker", extension: "json"),
              let semanticModel = loadData("FDCSemanticRanker", extension: "bin") else { return nil }
        return FDCSemanticRanker(metadataData: semanticMetadata, modelData: semanticModel)
    }

    /// P1 — flatten decoded signatures into the two shapes the matcher reads:
    /// `terms`, each code's full recall set (the `terms` array plus label,
    /// alias, title, article and ancestor terms), and `sources`, each code's
    /// source-separated label, alias, title and article sets with inherited
    /// ancestor terms excluded.
    internal static func flattenSignatures(_ sigs: SignaturesFile) -> (
        terms: [String: Set<String>],
        sources: [String: FDCSignatureSources]
    ) {
        var terms: [String: Set<String>] = [:]
        var sources: [String: FDCSignatureSources] = [:]
        for e in sigs.codes {
            // Each source set is built once and reused for the recall union.
            let label = Set(e.labelTerms ?? [])
            let alias = Set(e.aliasTerms ?? [])
            let title = Set(e.titleTerms ?? [])
            let article = Set(e.articleTerms ?? [])
            var recallTerms = Set(e.terms ?? [])
            recallTerms.formUnion(label)
            recallTerms.formUnion(alias)
            recallTerms.formUnion(title)
            recallTerms.formUnion(article)
            recallTerms.formUnion(e.ancestorTerms ?? [])
            terms[e.code] = recallTerms
            sources[e.code] = FDCSignatureSources(
                label: label, alias: alias, title: title, article: article)
        }
        return (terms, sources)
    }

    private static func load<T: Decodable>(_ name: String) -> T? {
        guard let url = Bundle.module.url(forResource: name, withExtension: "json"),
              let data = try? Data(contentsOf: url) else { return nil }
        return try? JSONDecoder().decode(T.self, from: data)
    }

    private static func loadData(_ name: String, extension fileExtension: String) -> Data? {
        guard let url = Bundle.module.url(forResource: name, withExtension: fileExtension) else {
            return nil
        }
        return try? Data(contentsOf: url)
    }
}
