// reduction_signals/reduction_candidate.rs
//
// The `ReductionCandidate` struct.

use genius_locus_kit::recall::RecallScoreVector;

/// One candidate handed to the reduction signals: the dense recall signal
/// (`score`) plus the hydrated content and the lattice anchor. Built from a GLK
/// `RecallHit` by `from_hit`. The `coarse_rank` is the candidate's 0-based
/// position in the coarse-grab pool — the deterministic tie-break basis.
#[derive(Debug, Clone)]
pub struct ReductionCandidate {
    /// The drawer's stable row id.
    pub id: String,
    /// The drawer's content (empty when the hit was not hydrated).
    pub content: String,
    /// The drawer's room display name resolved from the node tree
    /// (echoed in serialization).
    pub room: String,
    /// The dense per-lane recall signal carried from GLK (Step 2).
    pub score: RecallScoreVector,
    /// The candidate's UDC lattice code (`""` when unanchored).
    pub udc_code: String,
    /// The candidate's Wikidata Q-ID (`""` when the drawer carries none).
    /// The second half of the §8.3 lattice anchor — the `lattice` signal
    /// measures Q-ID graph distance over the pinned QIDClosure edges.
    pub qid: String,
    /// The candidate's optional UDC facet expression.
    pub udc_facets: Option<String>,
    /// The candidate's 0-based rank in the coarse-grab pool. The deterministic
    /// tie-break key for the bounded reduce.
    pub coarse_rank: usize,
    /// The candidate's event time (epoch seconds), or `None` when the hit
    /// carried no structured drawer. Read body-free.
    pub event_time: Option<i64>,
    /// The drawer's filed-at instant (epoch ms). Paired with `event_time`
    /// so date-seeking recall can distinguish REAL-dated memories
    /// (event_time != filed_at) from streaming captures. None when
    /// unhydrated.
    pub filed_at: Option<i64>,
    /// Whether the candidate is in a currently-believed state (drawer state
    /// Cluster A). Read body-free from the adjective state bitmap.
    pub is_currently_believed: bool,
    /// The composition precision score stamped during the weighted-sum fold
    /// (`reduce` / `reduce_late`). Callers (e.g. `precise_recall`) should
    /// surface this as `PreciseMatch.score` so discrimination classification
    /// operates on the re-rank signal, not the coarse fusion score.
    /// Defaults to 0.0 when a candidate has not been scored by a composition.
    pub precision_score: f64,
}
