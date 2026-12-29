//! `EstateCoordinator::seed_default_wings`: Idempotently seed the seven default wings on an open
//! estate.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// Idempotently seed the seven default wings on an open estate.
    ///
    /// This is the single seam that owns the default-wing seeding loop.
    /// Both the `provision` path (fresh estate) and the serve open path (bare
    /// re-open of an existing estate) call this method so every served estate
    /// always has its wings, regardless of how it was originally created.
    ///
    /// **Idempotency:** reads all existing `AI_Charter_Hint` drawers from the
    /// estate once. Wings whose hint drawer already exists are skipped. Wings that
    /// are absent are seeded with their canonical hint text via `seed_wing`.
    /// Calling this multiple times on the same estate is a safe no-op once all
    /// seven wings are present.
    ///
    /// **Encode routing:** when a Corpus is registered, hint drawers are
    /// indexed INLINE through the encode path — the same facts/index/
    /// fingerprint transform a queued drawer receives at drain — so seeding
    /// returns with the estate settled. Every hint in the `AI_Charter_Hint`
    /// room goes through the transform on every open: the engine's
    /// idempotence gate (content digest) turns a re-index of an unchanged
    /// hint into one digest compare, and the facts and fingerprint writes are
    /// upserts, so re-opening an estate does no queue work. (Deliberately
    /// does NOT key on
    /// a hint's `added_by`, which is provenance-only.)
    ///
    /// - `handle`: An open estate handle in the coordinator's registry.
    /// - `now`:    Write timestamp (epoch MILLISECONDS) for any hints seeded.
    ///             Milliseconds is what the store and HLC boundary consume;
    ///             seconds here stamp every seeded hint drawer as 1970.
    ///             Pass `SystemTime::now()` from serve entry points (acceptable
    ///             at an app boundary). Pass a fixed value in tests for determinism.
    /// - Returns: `Ok(())` on success, or a `GeniusLocusKitError` if the estate
    ///   is not in the registry or a `seed_wing` write fails.
    pub fn seed_default_wings(
        &mut self,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<(), GeniusLocusKitError> {
        let estate = self
            .estate_for(handle)
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("seed_default_wings: estate_for failed: {}", e),
            })?;

        // Read existing drawers to compute which wings are already present.
        // `all_drawers()` is a full corpus scan; estates are small
        // (7 hints + user content) and this is called once per open, not per request.
        let existing_drawers = estate
            .all_drawers()
            .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                reason: format!("seed_default_wings: all_drawers failed: {}", e),
            })?;
        // Identify already-seeded wings by finding drawers in room HINT_ROOM
        // ("AI_Charter_Hint") and resolving their wing names from the node tree
        // (a drawer stores only its parent node id — node-tree integrity).
        let node_names = build_node_name_map(self.node_stores.get(handle), &existing_drawers);
        let seeded_wings: std::collections::HashSet<String> = existing_drawers
            .iter()
            .filter(|d| {
                node_names.get(&d.parent_node_id)
                    .map(|(_, room)| room == locus_kit::default_wings::HINT_ROOM)
                    .unwrap_or(false)
            })
            .filter_map(|d| {
                node_names.get(&d.parent_node_id)
                    .map(|(wing, _)| wing.clone())
            })
            .collect();

        // The hint drawer is stamped with the corpus's primary model id when a
        // corpus is registered — the normal case, since provision and the serve
        // open path both wire the Corpus BEFORE calling this. The sentinel below
        // is reached only for a corpus-less estate (LocusOnly, no semantic lane,
        // or a bare serve open before wiring); such a drawer is row-only and is
        // re-stamped under the real model on the next reindex.
        let embedding_model_id = self
            .corpus_for(handle)
            .map(|c| c.model_id().to_string())
            .unwrap_or_else(|| "estate-provision".to_string());

        // Seed each wing whose hint drawer does not yet exist.
        // For estates already provisioned via `provision`, this loop is a no-op.
        let mut seeded_count = 0usize;
        for wing in DEFAULT_WINGS {
            if seeded_wings.contains(wing.name) {
                continue;
            }
            estate
                .seed_wing(wing.name, wing.hint, &embedding_model_id, now)
                .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                    reason: format!(
                        "seed_default_wings: seed_wing failed for '{}': {}",
                        wing.name, e
                    ),
                })?;
            seeded_count += 1;
        }

        // Encode routing: index hint drawers INLINE through the encode path —
        // the same facts/index/fingerprint transform a queued drawer receives
        // at drain, without touching the queue. Inline (not enqueued) on
        // purpose: seeding returns with the estate SETTLED — hints
        // BM25/vector indexed, fingerprinted, and the young fallback basis
        // converged via the post-ingest settle — so nothing races the first
        // user capture and no drain worker or lease is required at open.
        // Runs AFTER the seeding loop so it covers both the hints seeded just
        // now and hints seeded by an earlier open; every step is idempotent
        // (the engine's digest gate, upserting facts and lane writes), so the
        // re-open cost is a handful of digest compares. Skipped entirely when
        // no Corpus is registered (LocusOnly / bare open before wiring): a
        // corpus-less estate has no semantic lane; those hints are picked up
        // by reindex once a corpus exists.
        let mut settled_hints = 0usize;
        if let Some(corpus) = self.corpus_for(handle) {
            // Re-scan when the loop seeded new hints (they are not in the
            // first scan); otherwise reuse it.
            let drawers = if seeded_count > 0 {
                estate
                    .all_drawers()
                    .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                        reason: format!("seed_default_wings: all_drawers (post-seed) failed: {e}"),
                    })?
            } else {
                existing_drawers
            };
            let node_names = build_node_name_map(self.node_stores.get(handle), &drawers);
            for hint in drawers.iter().filter(|d| {
                node_names
                    .get(&d.parent_node_id)
                    .map(|(_, room)| room == locus_kit::default_wings::HINT_ROOM)
                    .unwrap_or(false)
                    && !d.content.is_empty()
            }) {
                // SSC facts BEFORE the index: the corpus adapter reads the
                // column when it composes the BM25 document (contract §6).
                crate::intake::write_ssc_facts(estate, hint, now);
                // Index (BM25 + vector lanes) through the engine's direct
                // path; the post-ingest settle inside index_content keeps the
                // young basis covering the growing corpus.
                corpus
                    .index_content(&hint.id, hint.filed_at)
                    .map_err(|e| GeniusLocusKitError::UnderlyingEstateFailure {
                        reason: format!(
                            "seed_default_wings: corpus index_content failed for '{}': {e}",
                            hint.id
                        ),
                    })?;
                // The encode rider's lane write, inline, with the seeding
                // `now` threaded for determinism.
                crate::brain::fingerprint_lane::write_structural_fingerprint(
                    self.vector_stores.get(handle),
                    &hint.id,
                    &hint.content,
                    now,
                );
                settled_hints += 1;
            }
        }

        // Counts are not returned to the caller.
        let _ = seeded_count;
        let _ = settled_hints;

        Ok(())
    }
}
