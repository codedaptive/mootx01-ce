// recall_fetch/scoped_binary_nearest.rs — ranks a scope's stored engrams by the binary metric.

use std::collections::HashMap;

use engram_lib::Engram;
/// The top `limit` of `payloads` (item id → stored engram) by the binary
/// metric, nearest first, ties by item id ascending. Each match carries the
/// values the lane and the Hamming back-fill read: Hamming, the popcount
/// distance and no score; Jaccard, `score` = the similarity (as `f32`,
/// widened) and `distance = round((1 − score) × 256)`. A payload that is not
/// an engram is skipped. `generation` is 0: the lane reads only `item_id`,
/// `distance` and `score`.
pub fn scoped_binary_nearest(
    probe: &Engram,
    payloads: &HashMap<String, synapsekit::engine::payload::VectorPayload>,
    model_id: &str,
    metric: synapsekit::engine::metric::DenseMetric,
    limit: usize,
) -> Vec<synapsekit::vector_store::VectorMatch> {
    use synapsekit::engine::metric::{BinaryMetric, DenseMetric};
    if limit == 0 { return Vec::new(); }
    let jaccard = metric == DenseMetric::Binary(BinaryMetric::Jaccard);
    let mut scored: Vec<(synapsekit::vector_store::VectorMatch, f32)> = Vec::with_capacity(payloads.len());
    for (id, payload) in payloads {
        let Ok(stored) = payload.as_engram() else { continue };
        if jaccard {
            let similarity = engram_lib::EngramLib::jaccard_similarities(probe, &[stored])[0] as f32;
            scored.push((synapsekit::vector_store::VectorMatch {
                item_id: id.clone(),
                distance: ((1.0 - f64::from(similarity)) * 256.0).round() as i32,
                model_id: model_id.to_string(),
                generation: 0,
                score: Some(f64::from(similarity)),
            }, similarity));
        } else {
            let distance = engram_lib::EngramLib::distance(probe, &stored) as i32;
            scored.push((synapsekit::vector_store::VectorMatch {
                item_id: id.clone(),
                distance,
                model_id: model_id.to_string(),
                generation: 0,
                score: None,
            }, (256 - distance) as f32 / 256.0));
        }
    }
    scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| a.0.item_id.cmp(&b.0.item_id)));
    scored.truncate(limit);
    scored.into_iter().map(|(m, _)| m).collect()
}
