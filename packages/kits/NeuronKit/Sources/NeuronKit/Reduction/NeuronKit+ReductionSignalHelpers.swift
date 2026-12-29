// NeuronKit+ReductionSignalHelpers.swift
//
// The signal helpers `NeuronKit.reductionScore` (NeuronKit+ReductionScore.swift) calls.

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import SubstrateML

extension NeuronKit {
    // MARK: - Signal helpers

    /// Vector closeness from an integer Hamming distance in 0…256:
    /// `(256 - distance) / 256`, so distance 0 → 1.0 and distance 256 → 0.0.
    /// The `noHammingDistance` sentinel (a hit that did not come from the vector
    /// lane) → 0, sorting such candidates below any real vector match on this
    /// signal alone.
    static func hammingSimilarity(_ distance: Int) -> Double {
        guard distance >= 0 else { return 0 }   // sentinel → 0
        let d = min(distance, 256)
        return Double(256 - d) / 256.0
    }

    /// Lattice anchor similarity in [0, 1]: `1 − LatticeDistance` per cookbook
    /// §8.3. The distance is
    /// αU·UDC-tree-distance + αQ·Wikidata-graph-distance with the reference
    /// alphas (0.5/0.5); the Wikidata half runs a depth-4 BFS over the pinned
    /// QIDClosure P31/P279 edges (vendored, offline — deterministic and
    /// byte-identical across ports). §8.3 semantics that differ from a naive
    /// prefix measure, on purpose:
    ///   - a missing Q-ID on either side = maximally far ON THAT AXIS (null
    ///     evidence never reads as closeness), so identical UDC codes without
    ///     Q-IDs score 0.5, not 1.0;
    ///   - the QUERY carrying no anchor at all (no UDC code AND no Q-ID) is
    ///     NEUTRAL (0.5) so unanchored queries neither reward nor punish.
    static func latticeAnchorSimilarity(
        queryUDC: String, queryQID: String,
        candidateUDC: String, candidateQID: String
    ) -> Double {
        if queryUDC.isEmpty && queryQID.isEmpty { return 0.5 }  // unanchored query → neutral
        let distance = LatticeDistance.distance(
            LatticeAnchorStr(udc: queryUDC, qid: QIDClosure.qidInt(queryQID)),
            LatticeAnchorStr(udc: candidateUDC, qid: QIDClosure.qidInt(candidateQID)),
            provider: qidClosureAdjacency)
        return clamp01(1.0 - distance)
    }

    /// The QIDClosure-backed adjacency for §8.3's Wikidata graph distance:
    /// direct P31/P279 neighbors in both directions over the pinned edge
    /// artifact. Numeric Q-IDs at the SubstrateML boundary map to the
    /// closure's "Q<n>" string form here.
    struct QIDClosureAdjacency: WikidataAdjacencyProvider {
        func neighbors(of qid: UInt64) -> Set<UInt64> {
            Set(QIDClosure.neighbors(of: "Q\(qid)").map(QIDClosure.qidInt))
        }
    }

    /// Shared adjacency instance (stateless; the closure artifact is a
    /// process-global load inside LatticeLib).
    static let qidClosureAdjacency = QIDClosureAdjacency()

    /// Monotonic squash of a non-negative raw score into [0, 1): `x / (1 + x)`.
    /// Negative inputs clamp to 0. Used for BM25, whose raw magnitude is
    /// unbounded and corpus-dependent — the squash preserves ranking without a
    /// fitted normalization constant.
    static func squash(_ x: Double) -> Double {
        guard x > 0 else { return 0 }
        return x / (1 + x)
    }

    /// Clamp a value into [0, 1].
    static func clamp01(_ x: Double) -> Double { min(max(x, 0), 1) }

    /// Content-marker temporal currency in [0, 1]. A record whose text declares
    /// it is the live version ("current", "current as of …", "as of <year>")
    /// scores high; one marked stale ("superseded", "deprecated", "obsolete",
    /// "no longer", "formerly") scores low; an unmarked record is neutral (0.5)
    /// so a corpus without currency markers neither rewards nor punishes on this
    /// signal. Case-folded substring checks — deterministic and locale-stable
    /// (ASCII markers). These markers separate a current fact from its
    /// superseded near-duplicates.
    static func temporalTextScore(_ content: String) -> Double {
        guard !content.isEmpty else { return 0.5 }
        let c = content.lowercased()
        // Stale markers dominate: a record that announces it is superseded is
        // stale even if it also contains the word "current" in passing.
        let staleMarkers = ["superseded", "deprecated", "obsolete", "no longer", "formerly", "outdated"]
        for m in staleMarkers where c.contains(m) { return 0.0 }
        let currentMarkers = ["current as of", "current ", "as of ", "presently", "now in effect"]
        for m in currentMarkers where c.contains(m) { return 1.0 }
        return 0.5
    }

    /// Exact distinctive-token match rate: of the query's distinctive tokens
    /// (numbers, proper nouns — see `distinctiveTokens`), the fraction present
    /// verbatim in the candidate's token set. This is the FINE discriminator —
    /// the literal "46 vs 11" separator: among look-alikes, only the candidate
    /// that contains the queried "46" / "Versailles" scores above 0. When the
    /// query names NO distinctive token the rate is 0 (the signal abstains
    /// rather than rewarding everything equally).
    static func tokenExactRate(query: String, candidate: String) -> Double {
        let distinctive = distinctiveTokens(query)
        guard !distinctive.isEmpty else { return 0 }
        let candidateTokens = Set(wordTokens(candidate))
        guard !candidateTokens.isEmpty else { return 0 }
        let matched = distinctive.filter { candidateTokens.contains($0) }.count
        return Double(matched) / Double(distinctive.count)
    }
}
