// RecallFormula.swift — GeniusLocusKit

import Foundation

/// The named formulas the Ranker can apply. The raw value is the name a
/// `RecallShape.formula` or the manifest key `recall_formula` carries.
///
/// The raw values are a wire contract read by the manifest, the Shape and the
/// fit script; do not rename them.
public enum RecallFormula: String, Sendable, Codable, CaseIterable {
    /// The unionBest weighted-column score: every normalised column times its
    /// adaptive budget times its Shape lane weight, plus the agreement and
    /// pinned bonuses. The span and cross columns (raw on the rows) are
    /// min-max normalised over the pool here and read through their own
    /// budget slices (`signal:span`, `signal:cross`; per-lane keys `span`,
    /// `cross`); a column no row was scored for is absent and its slice
    /// redistributes. The formula uses the cross column when it was scored
    /// and never asks for it (`readsCross` is false: scoring it costs a pair
    /// inference per head row).
    case weighted
    /// The normalised lane-rank score (`rows.final`) as is: no columns are
    /// combined. What `.raw` and `.rrf` unionBest scoring selects.
    case raw
    /// `raw` scaled by the dense discrimination factor. What `.discriminative`
    /// unionBest scoring selects.
    case discriminative
    /// Weighted reciprocal-rank fusion over the lane ranks:
    /// `Σ_lane w_lane / (k + rank)`, `k = 60`, over every lane in
    /// `context.rrfLanes` that ranked the row, each at its Shape weight. The
    /// hybrid and corpus-only lanes hand it their list lanes (locus, bm25,
    /// hamming); unionBest hands it every lane the rows carry a rank for
    /// (`RecallCandidateBuffer.laneRankKeys`: locus, graph, bm25, hamming,
    /// dense, span, cross), so a Shape or manifest that names `rrf` fuses the
    /// span and cross orders beside the supply lanes.
    case rrf
    /// The lexical column alone.
    case lexical
    /// `ln(1 + vector + dense + span) − bm25Penalty × bm25` over the
    /// normalised columns: the similarity lanes vote together on a log scale
    /// and the lexical lane is a penalty, so a row every similarity lane
    /// likes outranks a row only the keywords like. Parameters:
    /// `bm25Penalty` (0.55).
    case logBlend
    /// Rank consensus: each lane awards a position score `1 / (k + rank)` to
    /// the rows it ranked, and a row earns a bonus for every lane that placed
    /// it in the top 5, 10 or 20. Parameters: `k` (60), `bonusTop5` (0.05),
    /// `bonusTop10` (0.02), `bonusTop20` (0.01).
    case rankConsensus
    /// The cross-encoder's verdict: rows the MiniLM pair classifier scored
    /// rank by their best logit, above every row it did not score, which keep
    /// their `rows.final` order below. What a `rerankDirective` of `apply`
    /// selects.
    case crossRerank
    /// Log agreement over the rank utilities:
    /// `Σ_lane (w_lane / Σw) × ln u_lane` over the participating lanes that
    /// ranked the row, the weighted geometric mean's order: a poor rank costs
    /// a lot and one excellent lane cannot carry several poor ones. The rank
    /// utility is `u = (N − rank + 0.5) / N` over the pool of N rows.
    /// Parameters: the lane weights `w_locus` 0, `w_graph` 0, `w_bm25` 1,
    /// `w_hamming` 0, `w_dense` 1, `w_span` 1, `w_cross` 1 (a lane at weight
    /// 0 does not participate; Hamming is off because it is the same signal
    /// family as `dense`) and `missing` 0 (at 1 a participating lane that did
    /// not rank the row counts at the worst utility `0.5 / N` instead of
    /// dropping out). A row no participating lane ranked scores as one lane
    /// at the worst utility, the floor of every ranked row.
    case logAgreement
    /// Soft OR over the rank utilities: `(Σ_lane (w_lane / Σw) × u_lane^p)^(1/p)`;
    /// as `p` grows the strongest lane decides. Parameters: the lane weights
    /// and `missing` of `logAgreement`, plus `p` 2.
    case softOr
    /// Soft AND over the rank utilities: `1 − (Σ_lane (w_lane / Σw) × (1 − u_lane)^p)^(1/p)`;
    /// as `p` grows the weakest lane decides. Parameters as `softOr`.
    case softAnd
    /// Learned evidence: `Σ_lane w_lane × e_lane_bucket(rank)`, the bits a
    /// lane's rank bucket carries for relevance, learned offline by the fit
    /// script (`log2 P(bucket | relevant) / P(bucket | irrelevant)`) and
    /// carried by the manifest's `recall_formula_params` as
    /// `e_<lane>_<bucket>`: buckets 0…6 are ranks 1, 2–3, 4–5, 6–10, 11–20,
    /// 21–50, 51+, bucket 7 is unranked. A lane without a table entry for the
    /// row's bucket contributes nothing. Parameters: the lane weights of
    /// `logAgreement` and the table.
    case evidence
}
