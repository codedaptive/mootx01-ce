// per_signal_queries.rs: the public per-signal nearest and farthest float
// recalls, with and without the discrimination signal and a scope.

use super::*;
use crate::corpus::{discrimination_signal_from_outcome, FloatDiscriminationSignal, FloatLaneOutcome};
use synapsekit::engine::metric::FloatMetric;

impl CorpusContentEngine {
    /// Per-signal dense float nearest recall, keyed by content ID.
    ///
    /// - `metric`: the float distance function. Defaults to `FloatMetric::Cosine`
    ///   so callers that do not pass a metric see byte-identical behaviour.
    pub fn float_nearest_per_signal(
        &self,
        query: &str,
        limit: usize,
        metric: FloatMetric,
    ) -> Vec<(String, FloatLaneOutcome)> {
        self.float_per_signal(query, limit, true, metric, None, None, None, None)
    }

    /// Per-signal dense float FARTHEST (anti-similarity) recall.
    ///
    /// - `metric`: the float distance function. Defaults to `FloatMetric::Cosine`.
    pub fn float_farthest_per_signal(
        &self,
        query: &str,
        limit: usize,
        metric: FloatMetric,
    ) -> Vec<(String, FloatLaneOutcome)> {
        self.float_per_signal(query, limit, false, metric, None, None, None, None)
    }

    /// Per-signal dense float nearest recall WITH per-query discrimination signal.
    ///
    /// Same semantics and return shape as `float_nearest_per_signal`, but each entry
    /// carries an optional `FloatDiscriminationSignal` alongside the outcome.
    /// Discrimination is `Some` exactly when the outcome is `Hits` with ≥1 result.
    ///
    /// **Measurement only:** no behaviour change inside `CorpusContentEngine`.
    /// The coordinator (GLK) consumes the signal to discount the dense contribution
    /// when the lane self-reports degeneracy.
    ///
    /// See `FloatDiscriminationSignal` for the statistic definition.
    ///
    /// - `metric`: the float distance function; propagated to `float_nearest_per_signal`.
    pub fn float_nearest_per_signal_with_discrimination(
        &self,
        query: &str,
        limit: usize,
        metric: FloatMetric,
    ) -> Vec<(String, FloatLaneOutcome, Option<FloatDiscriminationSignal>)> {
        self.float_nearest_per_signal_with_discrimination_embedded(query, &HashMap::new(), limit, metric)
    }

    /// Per-signal dense float nearest recall with the discrimination signal,
    /// reusing the query embeddings the caller already holds. Same outcomes
    /// as `float_nearest_per_signal_with_discrimination`: a held slot whose
    /// model id is a key of `query_vectors` probes with that vector instead
    /// of embedding `query` again; any other slot embeds `query` itself, so a
    /// slot whose embedding fails or is empty reports the same dark outcome
    /// either way. Pass the map `embed_query_per_signal` returned for the same
    /// `query`, so one recall embeds the query once per signal.
    pub fn float_nearest_per_signal_with_discrimination_embedded(
        &self,
        query: &str,
        query_vectors: &HashMap<String, Vec<f32>>,
        limit: usize,
        metric: FloatMetric,
    ) -> Vec<(String, FloatLaneOutcome, Option<FloatDiscriminationSignal>)> {
        self.float_per_signal(query, limit, true, metric, None, None, Some(query_vectors), None)
            .into_iter()
            .map(|(model_id, outcome)| {
                let disc = discrimination_signal_from_outcome(&outcome);
                (model_id, outcome, disc)
            })
            .collect()
    }

    /// Per-signal dense float nearest recall with the discrimination signal,
    /// ranked over the content ids in `scope` only: the top `limit` of the
    /// scope's own stored rows, never the estate-wide top `limit` filtered
    /// afterwards (an estate-wide head can lie wholly outside a scope).
    ///
    /// Outcomes as `float_nearest_per_signal_with_discrimination_embedded`
    /// (an empty query, a dark provider, a vocabulary miss and a store error
    /// report the same cases), except that the rows ranked are the scope's:
    /// for each held slot the stored whole-record rows of the scope (vector
    /// index 1, the serving generation) are read in ONE batched call
    /// (`VectorStore::vectors_for_item_ids`, the read the dense back-fill
    /// makes), each is scored with the lane's metric and quantised as the
    /// back-fill quantises it, and the scope's hits are ranked nearest first,
    /// ties by content id, cut at `limit`. Each hit's similarity therefore
    /// equals `float_similarity_per_signal_embedded` for that id. An empty
    /// scope ranks nothing (`Hits([])`); a scope none of whose ids holds a
    /// row reports `UnavailableNoFloatRows`.
    ///
    /// Cost is linear in the scope (one batched read and one score per
    /// scoped row), independent of the estate's size. An engine indexing
    /// passage units ranks the scope through the exact admitted scan
    /// instead, which maps each passage to its content id.
    pub fn float_nearest_per_signal_with_discrimination_within(
        &self,
        query: &str,
        query_vectors: &HashMap<String, Vec<f32>>,
        limit: usize,
        metric: FloatMetric,
        scope: &HashSet<CorpusContentId>,
    ) -> Vec<(String, FloatLaneOutcome, Option<FloatDiscriminationSignal>)> {
        self.float_per_signal(query, limit, true, metric, None, None, Some(query_vectors), Some(scope))
            .into_iter()
            .map(|(model_id, outcome)| {
                let disc = discrimination_signal_from_outcome(&outcome);
                (model_id, outcome, disc)
            })
            .collect()
    }

    /// Per-signal dense float FARTHEST recall ranked over the content ids in
    /// `scope` only: the bottom `limit` of the scope's own stored rows,
    /// farthest first, ties by content id. Reads and values as
    /// `float_nearest_per_signal_with_discrimination_within`. An engine
    /// indexing passage units reports `StoreError`: the farthest scan has no
    /// admitted form.
    pub fn float_farthest_per_signal_within(
        &self,
        query: &str,
        limit: usize,
        metric: FloatMetric,
        scope: &HashSet<CorpusContentId>,
    ) -> Vec<(String, FloatLaneOutcome)> {
        self.float_per_signal(query, limit, false, metric, None, None, None, Some(scope))
    }
}
