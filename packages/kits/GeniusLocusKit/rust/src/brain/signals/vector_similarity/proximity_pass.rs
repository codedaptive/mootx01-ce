// brain/signals/vector_similarity/proximity_pass.rs — one proximity scan pass
// of the vector-similarity signal.

use corpus_kit::CorpusContentEngine;
use synapsekit::VectorStore;

use super::{proximity_scan_candidates, VectorSimilaritySignal};
use crate::brain::scheduler::api::*;
use crate::live_content_filter::LiveContentFilter;

impl VectorSimilaritySignal {
    /// Execute one proximity scan pass.
    ///
    /// The two-lane kNN scan is delegated to `proximity_scan_candidates`
    /// (shared with `EstateCoordinator::associate_sweep`) so the scan logic
    /// lives in exactly one place.
    ///
    /// A CorpusKit-tombstoned drawer is neither a probe nor a neighbour
    /// (`live`). A failed probe-side read ends the pass with one
    /// "probe-source scan failed" summary and no frames; a failed
    /// neighbour-side read empties only that probe's lookup in that lane
    /// (inside the shared scan core), and the other lookups still yield
    /// pairs.
    ///
    /// If `edge_checker` is provided, pairs with a persisted active edge
    /// are filtered out before emission.
    pub(super) fn proximity_pass(
        vector_store: &VectorStore,
        model_id: &str,
        proximity_threshold: i32,
        probe_limit: usize,
        corpus: Option<&CorpusContentEngine>,
        live: &LiveContentFilter,
        edge_checker: Option<&(dyn Fn(&str, &str) -> bool + Send + Sync)>,
        context: &SignalContext,
    ) -> Vec<SignalEmission> {
        let mut emissions = Vec::new();

        // Newest-first probe sample bounded by `probe_limit`: new captures
        // are what need association screening. The probe window is one-sided:
        // neighbors search the whole estate, so two dormant old items never
        // pair unless one was probed while recent — widening `probe_limit`
        // is how callers relieve that constraint. A CorpusKit-tombstoned
        // drawer is not a probe.
        let probe_sample = vector_store
            .recent_item_ids(probe_limit)
            .map_err(|e| format!("{e:?}"))
            .and_then(|ids| live.live_ids(ids).map_err(|e| e.to_string()));
        let item_ids = match probe_sample {
            Ok(ids) => ids,
            Err(e) => {
                emissions.push(SignalEmission::Diagnostic(DiagnosticReport {
                    title: "vector_similarity.scan.summary".into(),
                    detail: format!(
                        "probe-source scan failed: {}; signal={}",
                        e, context.signal_id.0
                    ),
                    observed_at_nanos: context.now_nanos,
                }));
                return emissions;
            }
        };

        // Two-lane kNN scan via shared core (also used by associate_sweep verb).
        // proximity_scan_candidates applies within-pass symmetric pair dedup
        // and returns unique (a, b, weight) candidates.
        // Neighbour reads go through `live`, so a tombstoned drawer is never
        // a neighbour; a failed tombstone read empties only that probe's
        // lookup in that lane.
        let (candidate_pairs, _non_unique_probes) = proximity_scan_candidates(
            vector_store,
            &item_ids,
            model_id,
            proximity_threshold,
            corpus,
            live,
            Self::NEIGHBOURS_PER_PROBE,
        );

        // Filter pairs that already have a persisted active edge
        // so VectorSimilaritySignal does not churn redundant Associate frames
        // on every 300-second pass when the vector neighbourhood is stable.
        // Fail-open: if the checker returns false on error the DB-level
        // uniqueness constraint (LocusKit v10) still blocks duplicate persistence.
        let emittable_pairs: Vec<(String, String, f64)> = if let Some(check) = edge_checker {
            candidate_pairs
                .iter()
                .filter(|(a, b, _)| !check(a.as_str(), b.as_str()))
                .cloned()
                .collect()
        } else {
            candidate_pairs.clone()
        };

        for (a, b, weight) in &emittable_pairs {
            emissions.push(SignalEmission::Associate(AssociationFrame {
                a: a.clone(),
                b: b.clone(),
                weight: *weight,
            }));
        }

        emissions.push(SignalEmission::Diagnostic(DiagnosticReport {
            title: "vector_similarity.scan.summary".into(),
            detail: format!(
                "5-minute proximity pass found {} candidate pair(s), emitting {}; signal={}",
                candidate_pairs.len(),
                emittable_pairs.len(),
                context.signal_id.0
            ),
            observed_at_nanos: context.now_nanos,
        }));

        emissions
    }
}
