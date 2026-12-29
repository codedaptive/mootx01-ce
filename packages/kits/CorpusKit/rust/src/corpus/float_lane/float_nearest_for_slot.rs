// One function of 214 lines; it stays whole under the small-files conversion's no-logic-change rule.

use super::super::*;
use intellectus_lib::{report, StatSample};
use synapsekit::SearchDirection;

impl Corpus {
    /// Dense float nearest-neighbour recall for ONE slot — the per-signal
    /// mechanics shared by `float_nearest` (default signal) and
    /// `float_nearest_per_signal` (every held signal).
    ///
    /// Embeds `query` via the slot provider's `embed_float`, ranks stored chunks
    /// for that slot's model_id by cosine over the in-house `FloatBruteForceIndex`,
    /// aggregates chunk hits to source (drawer) level, and returns an observable
    /// `FloatLaneOutcome`. The telemetry counters and the degradation contract
    /// are identical to the original single-provider `float_nearest`; the only
    /// change is that the slot is a parameter rather than the sole field, so for
    /// N=1 (default signal) the behaviour is byte-identical. The caller is
    /// responsible for the empty-query guard and the forced-error test hook (both
    /// live on the `float_nearest` entry point only).
    ///
    /// `direction` selects the objective:
    ///   - `Nearest`  — surface the most SIMILAR sources. The store returns the
    ///     nearest chunks; a source's score is its BEST (max) chunk cosine;
    ///     sources rank similarity DESCENDING.
    ///   - `Farthest` — surface the most DISSIMILAR sources ("find things UNLIKE
    ///     this"). The store returns the farthest chunks; a source's score is its
    ///     WORST (min) chunk cosine (a source is unlike the query only if even
    ///     its closest chunk is far); sources rank similarity ASCENDING.
    pub(super) fn float_nearest_for_slot(
        &self,
        slot: &ProviderSlot,
        query: &str,
        limit: usize,
        direction: SearchDirection,
    ) -> FloatLaneOutcome {
        // Attempt to embed the query via the float lane. A provider without a
        // float lane will error here — this is the expected opt-out path (not a
        // store error). Emit the dark_provider counter so callers can observe it.
        // float_nearest returns a FloatLaneOutcome (no Result), so the provider
        // Mutex is locked with a poison-tolerant fallback rather than `?`.
        let probe_result = {
            let guard = slot
                .handle
                .lock()
                .unwrap_or_else(|p| p.into_inner());
            guard.provider().embed_float(query)
        };
        let probe = match probe_result {
            Ok(p) if !p.is_empty() => p,
            Ok(_) => {
                // Provider returned an empty vector without throwing — structural
                // opt-out (provider has no float lane or no trained basis).
                report!(StatSample::metric(
                    "corpus.float_lane.dark_provider".to_string(),
                    1.0,
                    [("kit".to_string(), "CorpusKit".to_string())]
                        .into_iter().collect(),
                    {
                        use std::time::{SystemTime, UNIX_EPOCH};
                        SystemTime::now().duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs_f64()).unwrap_or(0.0)
                    },
                ));
                return FloatLaneOutcome::UnavailableProviderOptOut;
            }
            Err(SynapseKitError::EmbedFloatVocabMiss(_)) => {
                // Trained distributional provider: all query tokens were OOV.
                // Truthful relabel: the provider HAS a basis but none of the
                // query terms are in it — this is vocabMiss, not providerOptOut.
                report!(StatSample::metric(
                    "corpus.float_lane.dark_vocab_miss".to_string(),
                    1.0,
                    [("kit".to_string(), "CorpusKit".to_string())]
                        .into_iter().collect(),
                    {
                        use std::time::{SystemTime, UNIX_EPOCH};
                        SystemTime::now().duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs_f64()).unwrap_or(0.0)
                    },
                ));
                return FloatLaneOutcome::UnavailableNoVocabHit;
            }
            Err(_) => {
                // Any other error — structural opt-out (no float lane).
                report!(StatSample::metric(
                    "corpus.float_lane.dark_provider".to_string(),
                    1.0,
                    [("kit".to_string(), "CorpusKit".to_string())]
                        .into_iter().collect(),
                    {
                        use std::time::{SystemTime, UNIX_EPOCH};
                        SystemTime::now().duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs_f64()).unwrap_or(0.0)
                    },
                ));
                return FloatLaneOutcome::UnavailableProviderOptOut;
            }
        };

        let allowed = match self.ranking_sources() {
            Ok(allowed) => allowed,
            Err(error) => return FloatLaneOutcome::StoreError(error.to_string()),
        };
        // Exhaust the public admissible scan before source aggregation. This serves
        // either objective: farthest is computed from the complete admissible set,
        // not by reversing a nearest top-k. All cosine math stays in SynapseKit.
        let store_result: Result<_, SynapseKitError> = (|| {
            let mut fetch = limit.max(32);
            loop {
                let found = self.vector_store.find_nearest_float_accepting(
                    &probe, &slot.model_id, fetch, synapsekit::engine::metric::FloatMetric::Cosine,
                    &|id| uuid::Uuid::parse_str(id).is_ok_and(|id| allowed.contains_key(&id)),
                )?;
                if found.len() < fetch { return Ok(found); }
                fetch = fetch.checked_mul(2).ok_or_else(|| SynapseKitError::StoreUnavailable("float candidate bound overflow".into()))?;
            }
        })();
        let matches = match store_result {
            Ok(m) => m,
            Err(e) => {
                // Store threw, which is NOT expected. Print it so the error is never silent and
                // emit the store_error counter so dashboards surface the failure.
                let err_str = format!("{:?}", e);
                eprintln!("corpus.float_nearest: find_nearest_float failed — {}", err_str);
                report!(StatSample::metric(
                    "corpus.float_lane.store_error".to_string(),
                    1.0,
                    [("kit".to_string(), "CorpusKit".to_string())]
                        .into_iter().collect(),
                    {
                        use std::time::{SystemTime, UNIX_EPOCH};
                        SystemTime::now().duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs_f64()).unwrap_or(0.0)
                    },
                ));
                return FloatLaneOutcome::StoreError(err_str);
            }
        };

        // Empty matches — no float rows stored. Expected dark outcome.
        if matches.is_empty() {
            report!(StatSample::metric(
                "corpus.float_lane.dark_no_rows".to_string(),
                1.0,
                [("kit".to_string(), "CorpusKit".to_string())]
                    .into_iter().collect(),
                {
                    use std::time::{SystemTime, UNIX_EPOCH};
                    SystemTime::now().duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs_f64()).unwrap_or(0.0)
                },
            ));
            return FloatLaneOutcome::UnavailableNoFloatRows;
        }

        // Aggregate chunk-level cosine to SOURCE (drawer) level via the in-memory
        // reverse map: the vector item_id is the chunk uuid string;
        // chunk_source_map resolves it to the sourceID ingested under (the drawer
        // id in the GLK context), exactly as bm25_top_k_by_source does, so float
        // hits hydrate back to the real Drawer row.
        //   Nearest  — a source's similarity is its BEST (max) chunk cosine.
        //   Farthest — a source's anti-similarity is governed by its WORST (min)
        //              chunk cosine: a source is "unlike the query" only if even
        //              its closest chunk is far. Picking max here would surface
        //              sources with one near chunk — the opposite objective.
        // VectorMatch.distance is the cosine DISTANCE (1 − sim) ×10_000; recover
        // sim = 1 − dist/10_000.
        let csm = &allowed;
        let mut by_source: std::collections::HashMap<String, f32> =
            std::collections::HashMap::new();
        for m in &matches {
            let chunk_uuid = match uuid::Uuid::parse_str(&m.item_id) {
                Ok(u) => u,
                Err(_) => continue,
            };
            if let Some(source_id) = csm.get(&chunk_uuid) {
                let similarity = 1.0 - m.distance as f32 / 10_000.0;
                match direction {
                    SearchDirection::Nearest => {
                        let entry = by_source
                            .entry(source_id.clone())
                            .or_insert(f32::NEG_INFINITY);
                        *entry = entry.max(similarity);
                    }
                    SearchDirection::Farthest => {
                        let entry = by_source
                            .entry(source_id.clone())
                            .or_insert(f32::INFINITY);
                        *entry = entry.min(similarity);
                    }
                }
            }
        }

        // After aggregation: empty by_source means no chunks in the reverse
        // map (all chunks removed). Treat as no-rows dark.
        if by_source.is_empty() {
            report!(StatSample::metric(
                "corpus.float_lane.dark_no_rows".to_string(),
                1.0,
                [("kit".to_string(), "CorpusKit".to_string())]
                    .into_iter().collect(),
                {
                    use std::time::{SystemTime, UNIX_EPOCH};
                    SystemTime::now().duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs_f64()).unwrap_or(0.0)
                },
            ));
            return FloatLaneOutcome::UnavailableNoFloatRows;
        }

        // Sort by similarity, source_id ascending on tie — the universal
        // deterministic tie-break — and return the top `limit`.
        //   Nearest  — similarity DESCENDING (most similar first).
        //   Farthest — similarity ASCENDING (most dissimilar first).
        // The tie-break (source_id ascending) is identical in both directions.
        let mut ranked: Vec<(String, f32)> = by_source.into_iter().collect();
        ranked.sort_by(|a, b| {
            let primary = match direction {
                SearchDirection::Nearest => b.1.partial_cmp(&a.1),
                SearchDirection::Farthest => a.1.partial_cmp(&b.1),
            }
            .unwrap_or(std::cmp::Ordering::Equal);
            primary.then_with(|| a.0.cmp(&b.0))
        });
        ranked.truncate(limit);

        // Happy path — lane ran. Emit hit counter.
        let hit_count = ranked.len();
        report!(StatSample::metric(
            "corpus.float_lane.hit".to_string(),
            hit_count as f64,
            [("kit".to_string(), "CorpusKit".to_string())]
                .into_iter().collect(),
            {
                use std::time::{SystemTime, UNIX_EPOCH};
                SystemTime::now().duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs_f64()).unwrap_or(0.0)
            },
        ));
        FloatLaneOutcome::Hits(ranked)
    }
}
