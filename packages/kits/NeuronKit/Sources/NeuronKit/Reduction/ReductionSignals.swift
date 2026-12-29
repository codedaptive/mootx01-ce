// ReductionSignals.swift
//
// The composable precise-reduction signal components — the building blocks of
// the reduction ablation harness. Each signal is a PURE, DETERMINISTIC
// per-candidate scorer in [0, 1] over (query, candidate). A candidate carries
// the dense recall signal (the Step-2 `RecallScoreVector`: integer Hamming
// distance, per-lane bm25/vector/coOccurrence, the lattice anchor) plus the
// hydrated content — everything a reducer needs to rank the EXACT answer above
// its near-duplicate distractors.
//
// This is the catalogue the optimizer ablates over. No signal is pre-judged:
// the gauntlet ranks them. Adding a signal is a new `case` + one scorer arm;
// composing them is data-driven (`ReductionComposition`), not a new type per
// recipe.
//
// Layering (B-1): NeuronKit imports GeniusLocusKit and
// reads its output value types (`RecallHit`, `RecallScoreVector`, `Drawer`) —
// legal, NK depends on GLK. GLK never imports NeuronKit; the reduction climbs
// no recipe knowledge into GLK. Every field a signal reads is a GLK-or-below
// value type, so no inversion.
//
// Determinism: no clock, no RNG, no locale-sensitive transform beyond
// `lowercased()` (ASCII-folded, as the conformance vectors require). Every
// signal is a total function of its inputs.

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import SubstrateML

extension NeuronKit {

    /// A named precise-reduction signal component. Each case is a pure
    /// per-candidate scorer in [0, 1]; `mmr` is the one re-rank-over-the-set
    /// signal and is handled by the composition fold, not by `score`.
    ///
    /// The catalogue is OPEN — adding a signal is a new case plus one arm in
    /// `score(query:candidate:)`. None is pre-judged; the gauntlet ranks them.
    public enum ReductionSignal: String, Sendable, CaseIterable, Codable {
        /// Content-word match (reuses `NeuronKit.queryPrecision`): the fraction
        /// of the query's content words present in the candidate, plus the
        /// distinctive-token bonus. The "46 vs 11" separator's coarse half.
        case text
        /// Vector closeness from the integer Hamming distance:
        /// `(256 - distance) / 256`. The sentinel (no vector-lane hit) → 0.
        case hamming
        /// Matrix co-occurrence signal carried from GLK (`score.coOccurrence`).
        case matrix
        /// Lattice anchor similarity per cookbook §8.3 (`1 − LatticeDistance`):
        /// αU·UDC-tree distance + αQ·Wikidata graph distance over the pinned
        /// QIDClosure edges. Neutral (0.5) when the
        /// query is unanchored (no UDC code and no Q-ID).
        case lattice
        /// The raw BM25 lane score, squashed into [0, 1].
        case bm25
        /// The raw vector lane similarity (already normalized in [0, 1]).
        case vector
        /// DENSE FLOAT cosine similarity carried from GLK (`score.dense`): the
        /// TRUE float-embedding lane (Lane D), already normalized to [0, 1] as
        /// `(cosine + 1) / 2`. Body-free (dense): it reads the cosine the GLK
        /// dense lane computed, not the candidate's content, so it ranks an
        /// answer statement above a near-duplicate of the question — the case
        /// the 256-bit SimHash `hamming`/`vector` columns cannot separate. The
        /// sentinel (no dense-lane hit) is 0, sorting such candidates below any
        /// real dense match on this signal alone.
        case dense
        /// Exact distinctive-token / numeric match: does the candidate contain
        /// the query's distinctive tokens (numbers, proper nouns)? The fine
        /// discriminator — the literal "46 vs 11" separator.
        case tokenExact
        /// TEMPORAL CURRENCY from STRUCTURE (dense, body-free). Prefers a
        /// currently-believed record (drawer state Cluster A) over a superseded
        /// one, and the more-recent `eventTime`. Reads only structured columns
        /// preserved at `.bitmapOnly`, so it needs no body and is independent of
        /// the dreaming pass. Where currency is encoded in content rather than
        /// these fields, see `temporalText`.
        case temporalState
        /// TEMPORAL CURRENCY from CONTENT (needs body). Rewards an explicit
        /// "current as of <year>" currency marker and penalizes a "superseded"
        /// marker in the candidate's text, breaking the tie between an
        /// up-to-date fact and a stale earlier version that shares every content
        /// word.
        case temporalText
        /// SPLIT-FACT ASSEMBLY (set-level expansion). A reference code
        /// (`REF-NNNN`) in one record points at a partner record keyed by the
        /// same code; neither alone answers the query. This signal is a
        /// set-level EXPANSION (like `mmr`): after ranking, for each surfaced
        /// candidate carrying a reference code it pulls the partner record that
        /// shares that code up to immediately follow it, so both halves of the
        /// split fact are co-surfaced in the bounded set. Handled by the
        /// composition fold, not by the per-candidate `score`.
        case assembly
        /// Diversity re-rank (MMR). A set-level signal: it re-orders the pool to
        /// penalize redundancy. Handled by the composition fold via `mmrRank`,
        /// not by the per-candidate `score`.
        case mmr

        /// True when this signal is a set-level re-rank/expansion (`mmr`,
        /// `assembly`) rather than a pure per-candidate scorer. The composition
        /// fold routes these specially.
        public var isSetLevel: Bool { self == .mmr || self == .assembly }

        /// True when this signal reads the candidate's TEXT CONTENT (the body).
        /// The dense-first divide: `text` and `tokenExact` score over the
        /// content string, and `mmr` diversifies on content shingles, so all
        /// three need a hydrated body. `hamming`/`matrix`/`lattice`/`bm25`/
        /// `vector` score purely on the dense signal (Hamming distance, lane
        /// scores, UDC lattice) carried on the candidate WITHOUT a body. The
        /// narrow-then-hydrate reduce runs the body-free signals over the wide
        /// pool first, then hydrates only the survivors before evaluating the
        /// content signals — so the wide pool's bodies are never read.
        /// `temporalText` scores over
        /// the currency markers in the body, and `assembly` reads reference
        /// codes out of the body to link split halves, so both need a hydrated
        /// body. `temporalState` reads only the body-free structured columns
        /// (state cluster, eventTime), so it is dense like the other dense
        /// lanes.
        public var needsContent: Bool {
            switch self {
            case .text, .tokenExact, .mmr, .temporalText, .assembly: return true
            case .hamming, .matrix, .lattice, .bm25, .vector, .dense, .temporalState: return false
            }
        }
    }
}
