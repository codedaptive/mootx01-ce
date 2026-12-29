//! `EstateCoordinator::associate_sweep`: Run one bounded vector-similarity association sweep outside
//! the standing-signal scheduler.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    // MARK: - associate_sweep

    /// Run one bounded vector-similarity association sweep outside the standing-signal scheduler.
    ///
    /// Shape mirrors the accepted subject-sweep and hunt_contradictions patterns:
    /// one implementation, two triggers — the resident `VectorSimilaritySignal`
    /// cadence and this on-demand verb (dream step 3.5, benchmark protocol v2).
    ///
    /// Coverage:
    ///   - `probe_limit: None` → ALL item IDs ("everything" coverage).
    ///   - `probe_limit: Some(n)` → the `n` most-recently-filed item IDs.
    ///
    /// Determinism: probe order is `ORDER BY filed_at DESC, item_id ASC` — the
    /// ORDER BY guaranteed by `VectorStore::recent_item_ids`. Same-seed estates
    /// write the same association set on repeated calls, subject to the
    /// INSERT-OR-IGNORE dedup guard in `add_association`.
    ///
    /// Dedup: all existing active (non-tombstoned) associations are loaded upfront
    /// into a settled set before the scan runs. Tombstoned associations are
    /// excluded — a re-sweep may recreate a deleted association.
    ///
    /// Returns `AssociateSweepReport` with probed/candidate_pairs/written/deduplicated counts.
    pub fn associate_sweep(
        &self,
        handle: &EstateHandle,
        probe_limit: Option<usize>,
        now: i64,
    ) -> Result<AssociateSweepReport, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        use crate::brain::signals::vector_similarity::proximity_scan_candidates;

        let estate = self.estate_for_verb(handle)?;
        let remap_err = |e: locus_kit::error::LocusKitError| {
            VerbDispatchError::from(remap("associateSweep", "", e))
        };

        // A missing VectorStore is not an error — the estate simply has no
        // vector index yet. Return a zero report.
        let vector_store = match self.vector_stores.get(handle) {
            Some(store) => store,
            None => {
                return Ok(AssociateSweepReport {
                    probed: 0,
                    candidate_pairs: 0,
                    written: 0,
                    deduplicated: 0,
                    non_unique_probes: 0,
                })
            }
        };

        // Probe sample: recency-ordered item IDs bounded by probe_limit.
        // usize::MAX exhausts the table (all items), correct for None coverage.
        let limit = probe_limit.unwrap_or(usize::MAX);
        // A CorpusKit-tombstoned drawer is neither a probe nor a neighbour
        // (`LiveContentFilter`); a failed tombstone read degrades to an empty
        // pass, as a failed probe read does.
        let live = self.live_content_filter(handle);
        let item_ids = vector_store
            .recent_item_ids(limit)
            .ok()
            .and_then(|ids| live.live_ids(ids).ok())
            .unwrap_or_default();
        if item_ids.is_empty() {
            return Ok(AssociateSweepReport {
                probed: 0,
                candidate_pairs: 0,
                written: 0,
                deduplicated: 0,
                non_unique_probes: 0,
            });
        }

        // Durable settled set: load all ACTIVE (non-tombstoned) associations
        // so the sweep does not duplicate existing edges.
        let pair_key = |a: &str, b: &str| -> String {
            if a < b { format!("{}||{}", a, b) } else { format!("{}||{}", b, a) }
        };
        let mut settled_set: std::collections::HashSet<String> =
            std::collections::HashSet::new();
        for assoc in estate.all_associations().map_err(remap_err)? {
            if let (Some(a), Some(b)) = (
                assoc.source_drawer_id.as_deref(),
                assoc.target_drawer_id.as_deref(),
            ) {
                // Only active (non-tombstoned) associations enter the settled set.
                // Tombstoned rows are excluded — a re-sweep may recreate them.
                if assoc.tombstoned_at.is_none() {
                    settled_set.insert(pair_key(a, b));
                }
            }
        }

        // Two-lane kNN scan via shared core.
        // model_id default: "minilm-v6" — the drawer-keyed lane default, same as
        // hunt_contradictions. Corpus lane 2 mined when a corpus is registered.
        let model_id = "minilm-v6";
        let corpus = self.corpus_kits.get(handle).map(Arc::as_ref);
        let (candidates, non_unique_probes) = proximity_scan_candidates(
            vector_store,
            &item_ids,
            model_id,
            crate::brain::signals::vector_similarity::VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
            corpus,
            &live,
            crate::brain::signals::vector_similarity::VectorSimilaritySignal::NEIGHBOURS_PER_PROBE,
        );

        let mut written = 0usize;
        let mut deduplicated = 0usize;
        for (a, b, weight) in &candidates {
            let key = pair_key(a.as_str(), b.as_str());
            if settled_set.contains(&key) {
                deduplicated += 1;
            } else {
                let frame = LocusAssociateFrame {
                    a: a.clone(),
                    b: b.clone(),
                    weight: *weight,
                };
                match estate.associate(frame, now) {
                    Ok(_) => {
                        written += 1;
                        // Update settled set in-place to prevent within-pass
                        // re-attempts for the same pair from the other kNN direction.
                        settled_set.insert(key);
                    }
                    Err(_) => {
                        // Fail-soft: a single write failure (e.g. unknown drawer ID,
                        // transient storage error) does not abort the sweep. The
                        // INSERT-OR-IGNORE guard in add_association handles races.
                    }
                }
            }
        }

        Ok(AssociateSweepReport {
            probed: item_ids.len(),
            candidate_pairs: candidates.len(),
            written,
            deduplicated,
            non_unique_probes,
        })
    }
}
