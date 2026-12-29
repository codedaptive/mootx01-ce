// LatticeDistance.swift
//
// Lattice distance per cookbook § 8.3.
//
// The lattice anchor is a two-part address: a Universal Decimal
// Classification (UDC) code (numeric, hierarchical, treated here
// as a string of digits and dots) and an optional Wikidata Q-ID.
// Lattice distance between two anchors is a weighted sum:
//
//   lattice_distance(a, b)
//     = alpha_udc * udc_tree_distance(a.udc, b.udc)
//     + alpha_qid * wikidata_graph_distance(a.qid, b.qid)
//
// UDC component: [0, 2] in general. The divisor max(lenA, lenB) does
// not bound the numerator to [0, max], so UDC distance can exceed 1.0
// when both strings share no common prefix.
//
// UDC tree distance uses longest common prefix (in characters):
//   d_udc(a, b) = (len(a) - len(lcp))
//               + (len(b) - len(lcp))
//   normalized = d_udc / max(len(a), len(b))
//
// Divisor is max(len(a), len(b)) per glref oracle (cookbook § 8.3).
// Guard: when both strings are empty (maxLen = 0) return 0.0.
//
// Wikidata graph distance uses BFS over the subclass-of /
// instance-of / part-of edge set, bounded to depth 4, then
// exponentially normalized:
//   d_qid(a, b) = 1 - exp(-path_length / 3)    ∈ [0, 1)
//   if no path within depth 4: d_qid = 1.0
//
// The graph itself is opaque to the reference: it's accessed
// through a `WikidataAdjacencyProvider` protocol so the reference
// can be tested with synthetic graphs. Production code wires in
// Wikidata SPARQL or a local dump.
//
// Cookbook reference: § 8.3.

import Foundation
import SubstrateTypes

// MARK: - Combined lattice distance

public enum LatticeDistance {

    public static let defaultAlphaUDC: Double = 0.5
    public static let defaultAlphaQID: Double = 0.5

    /// Approximate distance over the integer-hashed `LatticeAnchor`
    /// form. Returns 0.0 for identical
    /// anchors and 1.0 otherwise. Production code uses the
    /// `LatticeAnchorStr` overload below for true tree distance;
    /// the hashed form loses prefix structure so binary equality
    /// is the most accurate proxy available at this layer.
    public static func distance(_ a: LatticeAnchor, _ b: LatticeAnchor) -> Float32 {
        return (a == b) ? 0.0 : 1.0
    }

    /// Approximate subtree check over the integer-hashed form.
    /// Returns true if anchors match exactly. Production code
    /// checks `child.udc.hasPrefix(parent.udc)` against the
    /// string form.
    public static func isInSubtree(_ child: LatticeAnchor, of parent: LatticeAnchor) -> Bool {
        return child == parent
    }

    /// Combined lattice distance between two anchors.
    public static func distance(
        _ a: LatticeAnchorStr,
        _ b: LatticeAnchorStr,
        provider: WikidataAdjacencyProvider,
        alphaUDC: Double = defaultAlphaUDC,
        alphaQID: Double = defaultAlphaQID
    ) -> Double {
        let udcDistance = UDCTreeDistance.distance(a.udc, b.udc)
        let qidDistance = WikidataGraphDistance.distance(
            from: a.qid, to: b.qid, provider: provider)
        return alphaUDC * udcDistance + alphaQID * qidDistance
    }
}

// MARK: - Properties
//
//   reflexive:    distance(a, a) = 0 always (lcp = len(a)).
//   symmetric:    distance(a, b) = distance(b, a) for UDC by
//                 construction. Wikidata symmetry depends on the
//                 WikidataAdjacencyProvider — this BFS implementation
//                 does not add reverse edges.
//   bounded:      with alpha_udc + alpha_qid = 1, distance ∈ [0, 1].
//   null-qid:     when either anchor has qid = 0, qid_distance = 1
//                 (no info ⇒ maximally far on that axis).
//
// MARK: - Cookbook references
//   § 8.3   Lattice distance definition
//   § 2.7   Lattice anchor on all nouns (I-16)
//   § 3.3   Block 1 fingerprint construction (also uses Q-ID closure)
