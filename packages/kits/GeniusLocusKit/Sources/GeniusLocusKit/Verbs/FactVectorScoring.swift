// FactVectorScoring.swift
//
// The relations of a kg-fact, as reads over its two span-store vectors (ADR
// fact-anchored candidate recall, Decision 1; storage in
// `Brain/FactVectorHalves.swift`). Which side is the probe is the meaning:
//
//   factsNearest      a probe (text or vector)  vs every fact's two halves
//   factsMatchingText a text, BM25              vs every fact's search projection
//                                                 (the whole fact when it has none)
//   memoriesForFact   one fact's two halves     vs every readable drawer's spans
//   memoriesForFacts  the same for many facts, one pass over the drawers
//   factsForMemory    one drawer's spans        vs every fact's two halves
//   factsLikeFact     one fact's two halves     vs every other fact's halves
//
// Each read is its own `GeniusLocusKit+<read>.swift` file; the internal
// helpers they share are in GeniusLocusKit+FactVectorReadHelpers.swift.
//
// A probe is scored against both halves alike; which half matched is
// reported, never used to route the search.
//
// SCORING (pinned by the conformance fixtures under
// Tests/Conformance/fact_vector_*.json):
//
//   - a stored row used as a probe is dequantised: u_i = Float(q_i) * scale;
//     a `.vector` probe is used as given; a `.text` probe is the encoder's
//     `encodeQuery` vector;
//   - every score is `SpanRerankStage.dotQuery(u, q:, scale:)` of the probe
//     against the target row: Σ (u_i × q_i) × scale, Float32, index order;
//   - a target row whose dimension differs from the probe's is skipped, and
//     a fact row whose vector_index is not 0 or 1 is not a half and is
//     skipped;
//   - pairs are visited fact-half-major: for each fact half in vector_index
//     order, for each drawer span (or other fact half) in index order; the
//     best replaces the running best only when STRICTLY greater, so the
//     lowest fact half, then the lowest span index, wins a tie;
//   - results sort by score descending, then id ascending in the byte order
//     of the stored id string; then the first `limit` are returned.
//
// VISIBILITY reuses the existing reads, never a new gate: a fact is visible
// when `recallKGFacts` returns it (active facts); a drawer is visible when the
// estate's default LocusKit recall returns it (currently believed, default
// sensitivity ceiling: normal and elevated visible, restricted and secret
// withheld). A drawer's span rows count only while its bit 27 (`spanIndexed`)
// is set, because a content write clears the bit before the old rows are
// replaced.
//
// The model whose rows are read is the registered span encoder's, or, with
// no encoder registered, the estate's active `encoder_models` row.

import Foundation
import CorpusKit
import CorpusKitProviders
import LocusKit
import SubstrateTypes
import SynapseKit

// MARK: - Scoring

/// The arithmetic every fact read shares (see the file header).
enum FactVectorScoring {

    /// A stored row as a float probe: `u_i = Float(q_i) * scale`.
    static func dequantise(_ row: SpanVectorRow) -> [Float] {
        row.int8.map { Float($0) * row.scale }
    }

    /// `probe` against the stored `row`, or nil when their dimensions differ.
    static func score(probe: [Float], row: SpanVectorRow) -> Float? {
        guard row.int8.count == probe.count else { return nil }
        return SpanRerankStage.dotQuery(probe, q: row.int8, scale: row.scale)
    }

    /// The two halves among a fact's rows, in vector_index order.
    static func halves(_ rows: [SpanVectorRow]) -> [(half: FactHalf, row: SpanVectorRow)] {
        rows.sorted { $0.index < $1.index }
            .compactMap { row in FactHalf(vectorIndex: row.index).map { ($0, row) } }
    }

    /// Score descending, then id ascending in UTF-8 byte order.
    static func ranks(_ a: (score: Float, id: String), before b: (score: Float, id: String)) -> Bool {
        if a.score != b.score { return a.score > b.score }
        return a.id.utf8.lexicographicallyPrecedes(b.id.utf8)
    }
}
