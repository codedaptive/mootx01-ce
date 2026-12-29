// stored_float_matches.rs: the stored whole-record rows of a set of content
// ids scored against a probe, and the scope's rows as lane matches.

use super::*;
use synapsekit::engine::metric::FloatMetric;

impl CorpusContentEngine {
    /// The stored whole-record rows of `content_ids` (vector index 1,
    /// `model_id`, the serving generation), read in ONE batched call and
    /// scored against `probe`: each row decoded through its `RIRepresentation`
    /// profile (FP32 otherwise), measured with `float_distance` (the index's
    /// own kernel) and quantised to four decimals, `round(distance × 10 000)`,
    /// as the store quantises a match distance. In `content_ids` order; an id
    /// with no row, a row that fails to decode and a row of another dimension
    /// are absent. Shared by the dense back-fill and the scoped lanes, so a
    /// scoped hit's value equals its back-fill value.
    pub(super) fn stored_float_distances(
        &self,
        probe: &[f32],
        model_id: &str,
        content_ids: &[String],
        metric: FloatMetric,
    ) -> Result<Vec<(String, f32)>, synapsekit::SynapseKitError> {
        let payloads = self.vector_store.vectors_for_item_ids(content_ids, model_id, 1)?;
        let representation = synapsekit::RIRepresentation::for_model_id(model_id)
            .filter(|profile| *profile != synapsekit::RIRepresentation::Fp32_2048);
        let mut out = Vec::with_capacity(payloads.len());
        for content_id in content_ids {
            let Some(payload) = payloads.get(content_id) else { continue };
            let stored = match representation {
                Some(profile) => match profile.decode(payload) { Ok(v) => v, Err(_) => continue },
                None => match payload.as_f32_vec() { Ok(v) => v, Err(_) => continue },
            };
            if stored.len() != probe.len() { continue; }
            let distance = synapsekit::engine::float_brute_force::float_distance(probe, &stored, metric);
            out.push((content_id.clone(), (distance * 10_000.0).round()));
        }
        Ok(out)
    }

    /// The scope's rows as the matches the per-signal lane aggregates: one
    /// `VectorMatch` per scoped content id holding a stored row, its
    /// `distance` the quantised distance `stored_float_distances` reports (so
    /// the lane's `1 − distance / 10 000` is the back-fill similarity). The
    /// ids are read in sorted order. A distance that is not finite, or outside
    /// `i32` once quantised, has no integer match distance and is skipped
    /// rather than saturating. The RI int8 profiles keep the unscoped lane's
    /// limits: cosine nearest reads only.
    pub(super) fn scoped_float_matches(
        &self,
        probe: &[f32],
        model_id: &str,
        scope: &HashSet<CorpusContentId>,
        nearest: bool,
        metric: FloatMetric,
    ) -> Result<Vec<synapsekit::vector_store::VectorMatch>, synapsekit::SynapseKitError> {
        let ri = synapsekit::RIRepresentation::for_model_id(model_id)
            .filter(|profile| *profile != synapsekit::RIRepresentation::Fp32_2048);
        if ri.is_some() && !(nearest && metric == FloatMetric::Cosine) {
            return Err(synapsekit::SynapseKitError::InvalidPayload(
                "RI int8 profiles support cosine nearest reads only".into()));
        }
        let mut ids: Vec<String> = scope.iter().cloned().collect();
        ids.sort();
        Ok(self.stored_float_distances(probe, model_id, &ids, metric)?
            .into_iter()
            .filter(|(_, d)| d.is_finite() && d.abs() <= i32::MAX as f32)
            .map(|(item_id, d)| synapsekit::vector_store::VectorMatch {
                item_id,
                distance: d as i32,
                model_id: model_id.to_string(),
                generation: 0,
                score: None,
            })
            .collect())
    }
}
