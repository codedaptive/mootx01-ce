// RecallFetchKey: the identity of a fetch.

use crate::recall::GLKRecallRequest;

/// The identity of a fetch: two calls with equal keys read the same lanes
/// over the same rows.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RecallFetchKey {
    pub estate: [u8; 16],
    pub query_text: String,
    /// The frame's canonical description: every field but the trace limit.
    pub frame: String,
    pub frontier_k: usize,
    /// The BM25 lane's list cap (`recall_settings::bm25_list_cap`): the
    /// recall effort level's cap, or frontier_k when that is deeper. The
    /// lexical read is the same at every cap; the list cut and the pool are not.
    pub bm25_list_cap: usize,
    /// The lexical lane's depth (`PlanInputs::lexical_depth`): the BM25 read
    /// at one depth is not the read at another.
    pub lexical_depth: usize,
    pub binary_metric: String,
    pub float_metric: String,
    pub anti_similar_lanes: Vec<String>,
    /// The `dense:<model_id>` lane weights the request's Shape carries (the
    /// provisioned defaults merged in), as `(key, f32 bits)` sorted by key:
    /// the dense consensus fold, and with it the pool, depends on them.
    pub dense_weights: Vec<(String, u32)>,
}

impl RecallFetchKey {
    /// The key of `request` at `frontier_k`, `bm25_list_cap` and
    /// `lexical_depth` on `estate`.
    pub fn new(
        estate: [u8; 16], request: &GLKRecallRequest, frontier_k: usize, bm25_list_cap: usize,
        lexical_depth: usize,
        binary_metric: synapsekit::engine::metric::DenseMetric,
        float_metric: synapsekit::engine::metric::FloatMetric,
    ) -> RecallFetchKey {
        let f = &request.frame;
        let mut anti: Vec<String> = request.recall_shape.as_ref()
            .map(|s| s.anti_similar_lanes.iter().cloned().collect()).unwrap_or_default();
        anti.sort();
        let mut dense_weights: Vec<(String, u32)> = request.recall_shape.as_ref()
            .map(|s| s.lane_weights.iter()
                .filter(|(k, _)| k.starts_with("dense:"))
                .map(|(k, w)| (k.clone(), w.to_bits())).collect())
            .unwrap_or_default();
        dense_weights.sort();
        RecallFetchKey {
            estate,
            query_text: request.query_text.clone().unwrap_or_default(),
            frame: format!("{:?}|{:?}|{:?}|{:?}|{:?}", f.filter_chain, f.hydration_level, f.limit, f.ordering, f.as_of),
            frontier_k,
            bm25_list_cap,
            lexical_depth,
            binary_metric: format!("{binary_metric:?}"),
            float_metric: format!("{float_metric:?}"),
            anti_similar_lanes: anti,
            dense_weights,
        }
    }
}
