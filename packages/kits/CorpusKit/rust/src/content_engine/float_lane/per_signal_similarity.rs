// per_signal_similarity.rs: the query embedded once per signal, and the
// per-signal similarity of stored whole-record vectors read by id.

use super::*;
use synapsekit::engine::metric::FloatMetric;

impl CorpusContentEngine {
    /// The query embedded once per held signal: model id → the vector the
    /// slot's `embed_float(query)` returns. A slot whose embedding fails or
    /// comes back empty is absent (its lanes are dark for this query). Empty
    /// query → empty map.
    pub fn embed_query_per_signal(&self, query: &str) -> HashMap<String, Vec<f32>> {
        let mut vectors = HashMap::new();
        if query.is_empty() {
            return vectors;
        }
        for slot in &self.slots {
            let handle = slot.handle.lock().unwrap();
            if let Ok(v) = handle.provider().embed_float(query) {
                if !v.is_empty() {
                    vectors.insert(slot.model_id.clone(), v);
                }
            }
        }
        vectors
    }

    /// Per-signal similarity of the stored whole-record vectors of
    /// `content_ids` to `query`: the value the nearest-neighbour search would
    /// have reported for each of them, read directly by id instead of by
    /// rank. An id with no stored row is absent from the result; the caller's
    /// dense back-fill gives every candidate every lane's value, so its 0 means
    /// low similarity, never "not fetched". Embeds `query` once per held slot
    /// (`embed_query_per_signal`) and scores through
    /// `float_similarity_per_signal_embedded`.
    pub fn float_similarity_per_signal(
        &self,
        query: &str,
        content_ids: &[String],
        metric: FloatMetric,
    ) -> Vec<(String, HashMap<String, f32>)> {
        let query_vectors = if content_ids.is_empty() { HashMap::new() } else { self.embed_query_per_signal(query) };
        self.float_similarity_per_signal_embedded(&query_vectors, content_ids, metric)
    }

    /// Per-signal similarity of the stored whole-record vectors of
    /// `content_ids` to an already-embedded query.
    /// For every held slot, in slot order: when `query_vectors` carries the
    /// slot's model id, the stored rows of every content id (vector index 1,
    /// the slot's model id, the serving generation) are read in ONE batched
    /// call (`VectorStore::vectors_for_item_ids`), decoded through the
    /// slot's `RIRepresentation` profile and scored with the index's own
    /// kernel (`float_distance`), then mapped to the lane's similarity
    /// `1 − round(distance × 10 000) / 10 000`. A slot absent from
    /// `query_vectors`, a content id with no row, a row that fails to decode
    /// or a row of another dimension is absent from that signal's map; a
    /// store error leaves the signal's map empty.
    pub fn float_similarity_per_signal_embedded(
        &self,
        query_vectors: &HashMap<String, Vec<f32>>,
        content_ids: &[String],
        metric: FloatMetric,
    ) -> Vec<(String, HashMap<String, f32>)> {
        let mut results = Vec::with_capacity(self.slots.len());
        for slot in &self.slots {
            let model_id = slot.model_id.clone();
            let mut similarities: HashMap<String, f32> = HashMap::new();
            let probe = match query_vectors.get(&model_id) {
                Some(v) if !v.is_empty() && !content_ids.is_empty() => v,
                _ => {
                    results.push((model_id, similarities));
                    continue;
                }
            };
            let Ok(distances) = self.stored_float_distances(probe, &model_id, content_ids, metric) else {
                results.push((model_id, similarities));
                continue;
            };
            for (content_id, quantised) in distances {
                similarities.insert(content_id, 1.0 - quantised / 10_000.0);
            }
            results.push((model_id, similarities));
        }
        results
    }
}
