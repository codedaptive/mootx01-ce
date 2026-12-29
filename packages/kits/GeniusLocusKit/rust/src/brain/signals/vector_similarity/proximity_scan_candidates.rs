// brain/signals/vector_similarity/proximity_scan_candidates.rs — the shared
// two-lane kNN proximity scan core.

use std::collections::HashSet;

use corpus_kit::CorpusContentEngine;
use synapsekit::engine::metric::DenseMetric;
use synapsekit::VectorStore;

use super::ladder_neighbours;
use crate::live_content_filter::LiveContentFilter;

/// Execute one two-lane kNN proximity scan over the given probe item IDs.
///
/// Shared core for `VectorSimilaritySignal::proximity_pass` (resident
/// cadence) and `EstateCoordinator::associate_sweep` (on-demand verb). One
/// implementation, two callers.
///
/// Returns candidate pairs `(a, b, weight)` with within-pass symmetric dedup
/// applied (`a < b` lexicographically). Does NOT filter against existing
/// associations — callers apply their own settled-set or edge-checker filter.
///
/// Neighbour reads go through `live`, so a CorpusKit-tombstoned drawer is
/// never a neighbour; callers drop tombstoned probes before the scan.
///
/// Two lanes are mined:
///   - Lane 1: drawer-keyed rows under the caller's `model_id`.
///   - Lane 2: drawer-keyed rows under the corpus provider's own model_id,
///     when a corpus is supplied. Shared-content 1.1 keys every row by
///     Drawer ID directly, so no chunk→drawer remap is needed.
///
/// Weight = 1.0 − (distance / 256). Identical vectors → 1.0.
///
/// ADMIN — weight is derived free from the already-computed proximity-gate
/// Hamming distance. It is carried on the AssociationFrame but VESTIGIAL
/// past the `associate` verb, which has no weight column to persist it into
/// (see coordinator/associate.rs, the drop site). Retained for a pre-2.0
/// gauntlet experiment on whether weight improves recall.
pub(crate) fn proximity_scan_candidates(
    vector_store: &VectorStore,
    item_ids: &[String],
    model_id: &str,
    proximity_threshold: i32,
    corpus: Option<&CorpusContentEngine>,
    live: &LiveContentFilter,
    neighbours_per_probe: usize,
) -> (Vec<(String, String, f64)>, usize) {
    let mut result: Vec<(String, String, f64)> = Vec::new();
    let mut non_unique_probes: usize = 0;
    // Canonical pair key: lexicographically smaller ID first so (A,B) and
    // (B,A) map to the same set element. Both lanes key on DRAWER ids.
    let mut seen_pairs: HashSet<String> = HashSet::new();

    // Lane 1 — drawer-keyed rows under the caller's `model_id`. Rows whose
    // item is not in this lane fail `get_vector` and fall through silently.
    for item_id in item_ids {
        let probe_engram = match vector_store.get_vector(item_id, model_id) {
            Ok(Some(e)) => e,
            _ => continue,
        };

        let (matches, non_unique) =
            ladder_neighbours(neighbours_per_probe, |limit| {
                live.nearest(vector_store, &probe_engram, model_id, limit, DenseMetric::HAMMING)
            });
        if non_unique {
            non_unique_probes += 1;
        }

        for m in matches {
            if m.item_id == *item_id {
                continue; // skip self-match
            }
            if m.distance > proximity_threshold {
                continue;
            }
            let (a, b) = if item_id.as_str() < m.item_id.as_str() {
                (item_id.clone(), m.item_id.clone())
            } else {
                (m.item_id.clone(), item_id.clone())
            };
            let pair_key = format!("{}||{}", a, b);
            if seen_pairs.insert(pair_key) {
                let weight = 1.0 - (m.distance as f64 / 256.0);
                result.push((a, b, weight));
            }
        }
    }

    // Lane 2 — the corpus provider's rows. Shared-content 1.1: the engine
    // keys every vector row by DRAWER ID, so a hit's item_id is the owning
    // drawer directly — no chunk→drawer remap.
    if let Some(corpus) = corpus {
        let corpus_model_id = corpus.model_id();
        for item_id in item_ids {
            let probe_engram = match vector_store.get_vector(item_id, &corpus_model_id) {
                Ok(Some(e)) => e,
                _ => continue,
            };
            let (matches, non_unique) =
                ladder_neighbours(neighbours_per_probe, |limit| {
                    live.nearest(vector_store, &probe_engram, &corpus_model_id, limit, DenseMetric::HAMMING)
                });
            if non_unique {
                non_unique_probes += 1;
            }
            for m in matches {
                if m.item_id == *item_id || m.distance > proximity_threshold {
                    continue;
                }
                let (a, b) = if *item_id < m.item_id {
                    (item_id.clone(), m.item_id.clone())
                } else {
                    (m.item_id.clone(), item_id.clone())
                };
                let pair_key = format!("{}||{}", a, b);
                if seen_pairs.insert(pair_key) {
                    result.push((a, b, 1.0 - (m.distance as f64 / 256.0)));
                }
            }
        }
    }

    (result, non_unique_probes)
}
