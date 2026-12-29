// recall_fetch/recall_fetched.rs — everything the compute stage reads, fetched once.

use std::collections::HashMap;

use engram_lib::Engram;
use locus_kit::drawer::Drawer;

use crate::recall_plan::RecallNeeds;
use crate::span_rerank::SpanRerankVector;
use super::RecallReadCounts;
/// Everything the compute stage reads, fetched once.
#[derive(Debug, Clone, Default)]
pub struct RecallFetched {
    /// The cells this record holds.
    pub needs: RecallNeeds,
    /// A lane exists to judge the question (a corpus and query text).
    pub has_query_intent: bool,
    /// Recoverable read failures, in the order the reads ran.
    pub degraded_stages: Vec<String>,

    /// The frame scan ran; its withheld count (meaningful when it ran).
    pub scan_ran: bool,
    pub scan_withheld: usize,
    /// The locus lane's ranked list (empty under a question).
    pub locus_list: Vec<(String, f32)>,

    /// The query engram (the Hamming back-fill reads it) and the lattice
    /// anchor, derived once.
    pub query_probe: Option<Engram>,
    pub query_lattice_anchor: Option<(String, String)>,

    /// The lane lists after the admissibility filter, the content tie-break
    /// sort and the caps.
    pub bm25_list: Vec<(String, f32)>,
    pub vector_list: Vec<(String, f32)>,
    pub dense_list: Vec<(String, f32)>,
    /// The lexical read to its full depth: score and 1-based rank by id.
    pub lexical_score_by_id: HashMap<String, f32>,
    pub lexical_rank_by_id: HashMap<String, usize>,
    /// The graph lane: each neighbour the frame admits → (its 0-based rank,
    /// the fixed 0.5 score). The rank is the neighbour's place among the
    /// admitted neighbours in discovery order (the anchors in order, each
    /// anchor's tunnels in filed order). A frame-excluded neighbour holds no
    /// rank.
    pub graph_score_map: HashMap<String, (usize, f32)>,
    /// The compute stage's rows, sorted by id: the pool, every lane's distinct
    /// proposal before the caps up to `RECALL_POOL_CEILING`
    /// (GENIUSLOCUSKIT_SPEC "Pool ceiling"). A row a cap cut is one of them,
    /// with no lane rank. The fills,
    /// the span rows and the ratings read these rows; `drawer_index` says
    /// which of them the frame admits.
    pub sorted_ids: Vec<String>,
    /// Distinct proposals the pool dropped at `RECALL_POOL_CEILING` (0 in
    /// normal use; nonzero only when the denial-of-service guard bound, which
    /// the fetch also logs).
    pub pool_ceiling_dropped: usize,

    pub dense_lane_status: Option<String>,
    pub dense_signals_by_id: HashMap<String, Vec<String>>,
    pub dense_discrimination_factor: f32,
    pub dense_consensus_boost: HashMap<String, f32>,
    pub dense_cosine_by_signal_by_id: HashMap<String, HashMap<String, f32>>,
    /// Dark dense signals (reason, model id); the compute stage emits the
    /// `dense_lane_dark` counter for them on every call.
    pub dense_dark_signals: Vec<(String, String)>,
    pub query_embeddings: HashMap<String, Vec<f32>>,

    /// The frame-admissible pool rows by id, without their bodies (the
    /// locus scan's rows carry what the frame's level gave them).
    pub drawer_index: HashMap<String, Drawer>,
    /// The pool load's sensitivity-withheld count (the question's candidates).
    pub pool_withheld: usize,
    /// The pool load succeeded (or had nothing to load). When false the
    /// rows it was for stay in the pool without a drawer: their
    /// admissibility is unknown, so they are degraded, never dropped.
    pub pool_load_succeeded: bool,

    /// Stored engrams of the rows the Hamming lane did not list.
    pub engram_by_id: HashMap<String, Engram>,
    /// The dense back-fill per signal for the rows the dense lane did not list.
    pub dense_fill: Vec<(String, HashMap<String, f32>)>,
    /// The span encoder's query vector and the span rows by id.
    pub span_query_vector: Option<Vec<f32>>,
    pub span_rows_by_id: HashMap<String, Vec<SpanRerankVector>>,
    /// The span read failed (the message for the log line).
    pub span_failure: Option<String>,
    pub rating_by_id: HashMap<String, f32>,
    pub ratings_fetched: bool,
    pub chest_diversity_preference: Option<String>,
    pub preference_fetched: bool,

    /// A read failed or a lane reported a store error: never cached.
    pub transient_failure: bool,
    /// The reads THIS call made (reset when a cached record serves a call).
    pub reads: RecallReadCounts,
}
