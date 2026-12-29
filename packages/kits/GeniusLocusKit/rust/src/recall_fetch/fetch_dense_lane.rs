// recall_fetch/fetch_dense_lane.rs — the dense lane per signal and its consensus fold.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use corpus_kit::CorpusContentEngine;

use crate::coordinator::float_metric_for;
use crate::recall::GLKRecallRequest;
use super::RecallFetched;
/// The dense lane per signal: the nearest list per held provider (the
/// farthest for an anti-similar signal), the discrimination factor from the
/// nearest pass, the dark-signal markers, and the consensus fold steered by
/// the `dense:<model_id>` weights. Returns the deduped dense list (id → max
/// forwarding cosine, quantised to 2 dp) in first-seen order. Under a named
/// scope (`scope` is `Some`) the nearest and farthest passes rank only the
/// scope's stored rows and take their top-k from those (CorpusKit's
/// `_within` reads); without one they rank the whole estate.
pub(super) fn fetch_dense_lane(
    request: &GLKRecallRequest,
    corpus: Option<&Arc<CorpusContentEngine>>,
    query_str: &str,
    frontier_k: usize,
    scope: Option<&HashSet<String>>,
    f: &mut RecallFetched,
) -> Vec<(String, f32)> {
    use corpus_kit::FloatLaneOutcome;
    let Some(c) = corpus else {
        f.dense_lane_status = Some("dark:noCorpus".to_string());
        return Vec::new();
    };
    if query_str.is_empty() {
        f.dense_lane_status = Some("dark:emptyQuery".to_string());
        return Vec::new();
    }
    f.query_embeddings = c.embed_query_per_signal(query_str);
    f.reads.query_embeddings += 1;
    let anti: HashSet<String> = request.recall_shape.as_ref()
        .map(|s| s.anti_similar_lanes.iter().cloned().collect()).unwrap_or_default();
    let metric = float_metric_for(request.recall_shape.as_ref());
    let nearest = match scope {
        Some(scope) => c.float_nearest_per_signal_with_discrimination_within(
            query_str, &f.query_embeddings, frontier_k, metric, scope),
        None => c.float_nearest_per_signal_with_discrimination_embedded(query_str, &f.query_embeddings, frontier_k, metric),
    };
    f.reads.dense_nearest_reads += 1;
    // The discrimination factor: the mean relative spread of the nearest
    // pass's hit signals over the saturation threshold 0.15 (3× the measured
    // saturated-regime mean of ~0.05), a linear ramp capped at 1.
    let saturation_threshold: f32 = 0.15;
    let spreads: Vec<f32> = nearest.iter().filter_map(|(_, _, d)| d.as_ref().map(|s| s.relative_spread)).collect();
    if !spreads.is_empty() {
        let mean: f32 = spreads.iter().sum::<f32>() / spreads.len() as f32;
        f.dense_discrimination_factor = (mean / saturation_threshold).min(1.0);
    }
    let nearest: Vec<(String, FloatLaneOutcome)> = nearest.into_iter().map(|(m, o, _)| (m, o)).collect();
    let per_signal: Vec<(String, FloatLaneOutcome)> = if anti.is_empty() {
        nearest
    } else {
        f.reads.dense_nearest_reads += 1;
        let mut farthest: HashMap<String, FloatLaneOutcome> = match scope {
            Some(scope) => c.float_farthest_per_signal_within(query_str, frontier_k, metric, scope),
            None => c.float_farthest_per_signal(query_str, frontier_k, metric),
        }.into_iter().collect();
        nearest.into_iter().map(|(model_id, outcome)| {
            if anti.contains(&format!("dense:{model_id}")) {
                if let Some(far) = farthest.remove(&model_id) { return (model_id, far); }
            }
            (model_id, outcome)
        }).collect()
    };
    let mut lists: Vec<(String, Vec<(String, f32)>)> = Vec::new();
    let mut order: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for (idx, (model_id, outcome)) in per_signal.into_iter().enumerate() {
        let dark = |reason: &str, f: &mut RecallFetched| {
            if idx == 0 { f.dense_lane_status = Some(format!("dark:{reason}")); }
        };
        match outcome {
            FloatLaneOutcome::Hits(matches) => {
                // A signal excluded by the Shape (w == 0) claims no provenance.
                let votes = request.recall_shape.as_ref()
                    .map(|s| s.weight(&format!("dense:{model_id}"))).unwrap_or(1.0) != 0.0;
                let mut ranked = Vec::with_capacity(matches.len());
                for (id, sim) in matches {
                    // Cosine in [−1, 1] mapped to [0, 1] as (sim + 1) / 2.
                    let dense = ((sim + 1.0) / 2.0).clamp(0.0, 1.0);
                    ranked.push((id.clone(), dense));
                    if seen.insert(id.clone()) { order.push(id.clone()); }
                    if votes { f.dense_signals_by_id.entry(id).or_default().push(model_id.clone()); }
                }
                lists.push((model_id, ranked));
            }
            FloatLaneOutcome::UnavailableProviderOptOut => {
                dark("providerOptOut", f);
                f.dense_dark_signals.push(("providerOptOut".into(), model_id));
            }
            FloatLaneOutcome::UnavailableNoFloatRows => {
                dark("noFloatRows", f);
                f.dense_dark_signals.push(("noFloatRows".into(), model_id));
            }
            FloatLaneOutcome::UnavailableNoVocabHit => {
                dark("vocabMiss", f);
                f.dense_dark_signals.push(("vocabMiss".into(), model_id));
            }
            FloatLaneOutcome::EmptyQuery => dark("emptyQuery", f),
            FloatLaneOutcome::StoreError(_) => {
                // A store error is transient: this record never serves another call.
                f.transient_failure = true;
                dark("storeError", f);
                f.dense_dark_signals.push(("storeError".into(), model_id));
            }
        }
    }
    let (boost, cosine) = crate::coordinator::EstateCoordinator::dense_consensus_boost(&lists, 60.0, &request.recall_shape);
    f.dense_consensus_boost = boost;
    #[cfg(feature = "developer")]
    for (model_id, list) in &lists {
        for (id, score) in list {
            f.dense_cosine_by_signal_by_id.entry(id.clone()).or_default().insert(model_id.clone(), *score);
        }
    }
    // Cosines quantised to 2 dp: provider training varies the mean cosine by
    // ~0.003 between two estates of one seed, so the content tie-break, not
    // float noise, decides a boundary item.
    order.into_iter().map(|id| {
        let raw = cosine.get(&id).copied().unwrap_or(0.0);
        (id, (raw * 100.0).round() / 100.0)
    }).collect()
}
