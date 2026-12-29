// EideticLib+Lookup.swift

import LatticeLib

extension EideticLib {

    /// Looks up the lattice anchor for a term. Deterministic
    /// against LatticeLib's pinned FDC artifacts.
    ///
    /// Delegates to `FDC.encodeAnchor`: the term is canonicalized to a
    /// concept bag and matched to an FDC code, and the bag's dominant
    /// Wikidata Q-ID is carried as the anchor concept. No network.
    ///
    /// Terminates with `fatalError` if the bundled FDC artifacts did
    /// not load. That is a build or configuration error. No placeholder
    /// anchor is returned, so an unresolved identity is never fabricated.
    public static func lookup(_ term: String) -> Anchor {
        guard FDC.isAvailable else {
            fatalError(
                "EideticLib: FDC artifacts failed to load — " +
                "build/configuration error. The bundled canon is missing " +
                "from this binary. No anchor can be produced. Fix the build."
            )
        }

        return anchorFromEncoded(FDC.encodeAnchor(term))
    }

    /// Content-aware non-recording lookup. `.code` anchors nonempty input at
    /// FDC `005`, with a language Q-ID when detection is decisive; `.text`
    /// takes the same path as `lookup(_:)`.
    ///
    /// Never records novel tokens (SPEC B-7). Content classified by kind is
    /// user content, so it must not reach the novel-token pool.
    public static func lookup(
        _ term: String,
        contentKind: EideticContentKind
    ) -> Anchor {
        guard FDC.isAvailable else {
            fatalError(
                "EideticLib: FDC artifacts failed to load — " +
                "build/configuration error. The bundled canon is missing " +
                "from this binary. No anchor can be produced. Fix the build."
            )
        }

        let fdcKind: FDCContentKind = contentKind == .code ? .code : .text
        return anchorFromEncoded(FDC.encodeAnchor(
            term, contentKind: fdcKind, recordNovel: false))
    }

    /// The encoder-to-anchor mapping both lookups use.
    /// The default reads `FDC.dataVersion`, which builds the FDC bundle;
    /// production callers omit it. Tests pass a fixture version to check
    /// the mapping without the build (S-326).
    static func anchorFromEncoded(
        _ encoded: (code: String?, conceptQID: String?),
        dataVersion: String = FDC.dataVersion
    ) -> Anchor {
        guard let code = encoded.code else {
            // The encoder returns nil only for empty or whitespace-only
            // input; that gives the empty anchor at confidence 0.
            return Anchor(
                code: "",
                wikidataQID: nil,
                confidence: 0,
                dataVersion: dataVersion
            )
        }

        // FDC carries no calibrated confidence score; a resolved code
        // is reported at `medium` (32 in the provenance confidence value
        // set: 0=null, 16=low, 32=medium, 48=high, 56=verified).
        return Anchor(
            code: code,
            wikidataQID: encoded.conceptQID,
            confidence: 32,
            dataVersion: dataVersion
        )
    }
}
