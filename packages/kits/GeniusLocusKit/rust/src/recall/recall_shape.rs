// RecallShape: the signed per-lane steering vector for the RRF fusion. Its
// impl blocks live in `recall_shape/`.

use std::collections::HashMap;
use std::collections::HashSet;

mod builders;
mod lane_keys;
mod preset;
mod preset_description;
mod weights;

/// A SIGNED, per-lane steering vector for the RRF fusion.
///
/// Makes the reciprocal-rank fusion STEERABLE without changing the fusion
/// algorithm: a lane's rank mass is multiplied by its signed weight before the
/// per-id sum, so a recipe can forward, exclude, or suppress individual signals.
/// This is the ENGINE knob; named presets are a separate layer built on top.
///
/// ## Lane-key scheme
///
/// Weights are keyed by a STABLE lane identifier string. This is the COMPLETE
/// steerable surface (the keys the optimizer and the preset roster target),
/// spanning the retrieval lanes and the matrix/graph/preference scoring columns:
///   Retrieval lanes (steer the RRF fusion AND the unionBest weighted columns):
///   - `"locus"`           — the LocusKit bitmap lane.
///   - `"bm25"`            — the CorpusKit BM25 keyword lane.
///   - `"hamming"`         — the 256-bit SimHash-Hamming vector lane.
///   - `"dense"`           — the aggregate dense float column in the unionBest
///     weighted score (per-signal `dense:<modelID>` keys steer the consensus
///     fold that builds that column).
///   - `"dense:<modelID>"` — a per-signal DENSE float lane, one key per held
///     embedding provider.
///   Matrix/graph/preference columns (steer ONLY the unionBest matrixAware
///   weighted score; a no-op under raw/rrf, where the matrix columns are dark):
///   - `"fieldFit"`        — the FDC field-fit column.
///   - `"coOccurrence"`    — the MatrixTier co-occurrence column.
///   - `"temporal"`        — the MatrixTier temporal-relevance column.
///   - `"graph"`           — the connection-graph column.
///   - `"preference"`      — the learned-preference column.
///   Column-budget keys, namespace `signal:` (COL-1; steer ONLY the unionBest
///   MatrixAware weighted score). Where the per-lane keys SCALE a column's
///   term, a `signal:*` key at 0 EXCLUDES the whole column and REDISTRIBUTES
///   its `RecallWeights` budget over the remaining columns (see
///   `recall_signal_budget::RecallSignalBudget`). `1.0`/absent neutral, `<0`
///   suppresses, other positive values scale without redistribution:
///   - `"signal:locus"`, `"signal:bm25"`, `"signal:vector"` (Hamming + dense),
///     `"signal:fieldFit"`, `"signal:matrix"` (coOccurrence + temporal),
///     `"signal:graph"`, `"signal:preference"`, `"signal:agreement"`.
///   Stage switches in the same `signal:` family, with no budget slice:
///   - `"signal:encoder"` — the span column switch (`0` leaves the column unscored).
///   - `"signal:facts"` — the `facts.vectors` recall signal's stage switch.
///     No recall stage reads it yet: its consumer is the recall signal
///     registry, which is not built.
///
/// A lane whose key is ABSENT uses the default weight `1.0`; an empty map
/// reproduces the uniform fusion exactly, as a `None` shape does.
///
/// ## Signed-weight semantics
///
/// `fused(id) = Σ_L w_L · 1/(k + rank_L(id) + 1)`:
///   - `w > 0` — FORWARD; larger `w` amplifies the lane's rank mass (`1.0` neutral).
///   - `w == 0` — EXCLUDE; the lane contributes nothing (votes dropped).
///   - `w < 0`  — SUPPRESS; the lane SUBTRACTS its rank mass, DEMOTING a candidate
///     it ranks high. Distinct from anti-similarity retrieval (which changes which
///     candidates the store returns).
///
/// ## Anti-similarity (`anti_similar_lanes`)
///
/// A DENSE lane key (`"dense:<modelID>"`) in `anti_similar_lanes` flips that
/// lane's OBJECTIVE from nearest to FARTHEST: it surfaces the most DISSIMILAR
/// sources ("find things UNLIKE this") via CorpusKit's
/// `float_farthest_per_signal`, and those dissimilar candidates become the
/// lane's voters in the same RRF/consensus fold. DISTINCT from a negative
/// weight: anti-similarity changes WHICH candidates the store returns (the
/// farthest), then FORWARDS them; a negative weight keeps the NEAREST and
/// SUBTRACTS their mass (demotes the similar). The two compose. An empty set ⇒
/// every lane nearest ⇒ byte-identical to the uniform fusion. Only
/// `"dense:<modelID>"` keys are honoured.
#[derive(Debug, Clone, PartialEq)]
pub struct RecallShape {
    /// Signed per-lane weights keyed by the stable lane identifier. A missing key
    /// defaults to `1.0`. `0` excludes a lane; a negative value suppresses
    /// (demotes) the lane's high-ranked candidates.
    pub lane_weights: HashMap<String, f32>,
    /// Dense lane keys (`"dense:<modelID>"`) whose objective is FARTHEST rather
    /// than nearest — anti-similarity retrieval. Empty ⇒ every lane nearest ⇒
    /// byte-identical to the uniform fusion. Distinct from a negative weight; the two
    /// compose. See the type-level "Anti-similarity" note.
    pub anti_similar_lanes: HashSet<String>,
    /// Optional candidate-pool depth override. `None` keeps the coordinator's
    /// computed default `min(max(limit * 4, 64), 256)`. When set, the value is
    /// clamped to `[FRONTIER_K_FLOOR, FRONTIER_K_CEILING]`.
    pub frontier_k: Option<usize>,
    /// Binary-lane metric selector: "hamming" (default) or
    /// "jaccard". Unknown values degrade to Hamming (shape contract).
    pub binary_metric: String,
    /// Float-lane metric selector: "cosine" (default),
    /// "l2", or "dot". Unknown values degrade to cosine (shape contract — a
    /// shape must degrade, never fail).
    ///
    /// Semantics:
    /// - "cosine": 1 − cos(a,b). Scale-invariant; the historical default.
    /// - "l2": Euclidean distance √Σ(aᵢ−bᵢ)². Magnitude-sensitive.
    /// - "dot": negative dot product −Σ(aᵢbᵢ). For dot-product-trained embeddings.
    pub float_metric: String,
    /// Matrix-signal weighting selector: "counts" (default —
    /// the canonical i64 count matrices) or "decayed" (the §8.13
    /// exp-decayed projections). Unknown values degrade to counts.
    pub matrix_weighting: String,
    /// The Ranker formula this shape selects (`RecallFormula::as_str`), or
    /// `None` to let the estate manifest (`recall_formula`, with a per-wing
    /// `recall_formula.<wing>` override) and then the scoring strategy decide.
    /// The shape is the doorway to the calculation: the formula is the
    /// calculation. An unknown name degrades to `None` (a shape degrades,
    /// never fails).
    pub formula: Option<String>,
    /// Parameter overrides for the selected formula, applied over the
    /// manifest's `recall_formula_params` table, which is applied over the
    /// formula's defaults.
    pub formula_parameters: HashMap<String, f32>,
}
