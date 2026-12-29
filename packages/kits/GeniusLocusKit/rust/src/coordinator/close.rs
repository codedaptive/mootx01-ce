//! `EstateCoordinator::close`: Remove an estate from the registry.
//! Over 150 lines: one method; splitting it would be a logic edit, outside this mechanical conversion.

use super::*;

impl EstateCoordinator {
    /// Remove an estate from the registry. The handle becomes stale;
    /// subsequent `estate_for` lookups return `EstateNotOpen`.
    ///
    /// Drops EVERY per-estate registry entry for the handle, not a subset:
    /// handles are stable across reopens, so anything left behind resolves on
    /// the next open of the same estate as state the caller never registered.
    /// That includes the recall settings slot when it names the handle, and
    /// then the settings in force (`recall_settings`) return to
    /// `RecallSettings::UNSET`. A handle that is not open answers
    /// `EstateNotOpen` before the slot is touched.
    /// `close_clears_every_per_estate_registry`
    /// (tests/estate_close_completeness/registries.rs) fills every per-estate
    /// registry its not-populated list does not name, across a provisioned and
    /// a frozen estate, and fails when one still holds its handle after `close`.
    pub fn close(&mut self, handle: &EstateHandle) -> Result<(), GeniusLocusKitError> {
        if let Some(open) = self.estate_open_flags.remove(handle) {
            open.store(false, std::sync::atomic::Ordering::SeqCst);
        }
        // Worker never takes the coordinator lock. Join before releasing storage.
        if let Some(worker) = self.matrix_refresh_workers.remove(handle) {
            worker.close();
        }
        // The recall signal log path is per estate: dropped with the rest so a
        // reopen never inherits a log the caller did not configure.
        #[cfg(feature = "developer")]
        self.signal_logs.borrow_mut().remove(handle);
        // The union-best fetch cache and its generation: handles are equal
        // across reopens, so a reopened estate must not serve a pool read
        // before the close. With the cache gone the generation restarts.
        self.recall_fetch_caches.borrow_mut().remove(handle);
        self.recall_generations.borrow_mut().remove(handle);
        self.last_recall_read_counts.borrow_mut().remove(handle);
        self.retrain_entry_census_cursors.borrow_mut().remove(handle);
        self.room_rollup_watches.borrow_mut().remove(handle);
        if self.registry.remove(handle).is_none() {
            return Err(GeniusLocusKitError::EstateNotOpen {
                estate_uuid: handle.estate_uuid,
            });
        }
        self.recall_stores.remove(handle);
        self.grant_stores.remove(handle);
        self.scope_vaults.remove(handle);
        // CorpusKit owns the encode pipeline: cancel the Corpus's ingest drain
        // worker and drop its queue BEFORE releasing the corpus registration, so
        // no orphan worker outlives the estate.
        if let Some(corpus) = self.corpus_kits.get(handle) {
            corpus.drop_ingest_queue();
        }
        self.corpus_kits.remove(handle);
        self.encode_owed_cache.borrow_mut().remove(handle);
        self.vector_stores.remove(handle);
        self.corpus_index_states.remove(handle);
        self.span_encoders.remove(handle);
        self.span_encoder_lanes.borrow_mut().remove(handle);
        self.bulk_span_encoders.borrow_mut().remove(handle);
        self.encoder_lane_off_logged.borrow_mut().remove(handle);
        self.fact_extractors.remove(handle);
        self.lattice_scorers.remove(handle);
        self.fact_extractor_recipe_ids.remove(handle);
        self.preferred_worker_configurations.remove(handle);
        self.local_execution_input_providers.remove(handle);
        self.fact_qualifiers.remove(handle);
        self.fact_qualification_policies.remove(handle);
        self.fact_qualification_languages.remove(handle);
        self.span_rerank_sources.remove(handle);
        self.pair_scorers.borrow_mut().remove(handle);
        self.bulk_pair_scorers.borrow_mut().remove(handle);
        // Derived-rebuild span depth (moot_rebuild_status) and span
        // generation: no worker to tear down — remove both so a reopened
        // same-estate handle never inherits a stale span, and a span token
        // issued before this close (a background run that outlives it)
        // closes nothing of a later open.
        self.derived_rebuild_depth.borrow_mut().remove(handle);
        self.derived_rebuild_generations.borrow_mut().remove(handle);
        self.derived_rebuild_progress.borrow_mut().remove(handle);
        self.rebuild_progress_observers.borrow_mut().remove(handle);
        self.centroid_rebuild_progress_observers.borrow_mut().remove(handle);
        self.deferred_fact_vectors.borrow_mut().remove(handle);
        self.serve_transports.borrow_mut().remove(handle);
        // The duty-queue single-occupancy set and the host-supplied
        // batch limits are per-estate registries like any other — handles
        // are equal across reopens, so leaving either behind lets a reopened
        // estate inherit a stale in-process "already queued" marker (silently
        // dropping a duty enqueue that should have gone through) or a
        // batch-limit override the caller never re-supplied for this open.
        self.duty_queued.borrow_mut().remove(handle);
        self.pending_retrain_reasons.borrow_mut().remove(handle);
        self.duty_claim_leases.borrow_mut().remove(handle);
        self.last_reindex_completed.borrow_mut().remove(handle);
        self.duty_limits.borrow_mut().remove(handle);
        self.duty_census.borrow_mut().remove(handle);
        self.anomaly_sweep_owed.borrow_mut().remove(handle);
        self.fact_vector_cursors.borrow_mut().remove(handle);
        self.retired_fact_sweep_cursors.borrow_mut().remove(handle);
        self.facts_backfill_cursors.borrow_mut().remove(handle);
        // Detach the background fact pass: before its next page it finds its
        // serial no longer current and ends, so it never walks a reopened
        // estate's debt; its finish finds no entry with its serial, so it
        // leaves the span depth (dropped above) alone.
        self.fact_vector_passes.borrow_mut().remove(handle);
        // Drop the subject-backfill rider. A producer is registered
        // against a handle, and handles are stable across reopens of the same
        // estate (`handle.rs` — `estate_uuid` comes from the manifest, so
        // reopening yields an EQUAL handle). Leaving the entry here would let a
        // reopened estate resolve to a producer that was never re-registered:
        // `drain_statuses_at` would render the `subject_backfill` lane as live and
        // `subject_backfill_sweep` — which authorises on map presence alone —
        // would hand full drawer content to it. Dropping the entry returns the
        // lane to its dark default, which is what a freshly-opened estate must
        // see.
        self.subject_producers.remove(handle);
        // The lane wait goes with the producer: a reopened estate's first
        // sweep asks its producer.
        self.subject_backfill_waits.borrow_mut().remove(handle);
        #[cfg(test)]
        self.receiver_acceptance_decisions.borrow_mut().remove(handle);
        // Drop the audit log and matrix tier with the estate — a closed handle
        // must not resolve to a live log or a stale recall tier.
        self.audit_logs.remove(handle);
        self.matrix_tiers.remove(handle);
        self.matrix_frozen_handles.remove(handle);
        // Drop the graph cache and preference store with the estate — a closed
        // handle must not resolve to a stale recall accelerator. Both are pure
        // score lookups registered by the caller (`register_graph_cache` /
        // `register_preference_store`); nothing re-mints them lazily, so a
        // reopened estate correctly scores their columns at 0.0 until the
        // caller registers again.
        self.graph_caches.remove(handle);
        self.preference_stores.remove(handle);
        // Drop the node topology provider. A closed handle must not resolve to a
        // stale provider.
        self.node_topology_providers.remove(handle);
        // Drop the node store (node-tree integrity name resolution).
        self.node_stores.remove(handle);
        // Drop the retained Storage arc (`capture_batch`).
        self.storages.remove(handle);
        // Drop the sync engine so no engine reference outlives the estate.
        self.sync_engines.remove(handle);
        // Drop the dreaming queue and HLC. No drain worker to cancel: the lease
        // belongs to the drainer.
        self.dreaming_queues.borrow_mut().remove(handle);
        // Drop the recall-trace writer's back-off with the queue it paces.
        self.recall_trace_write_calm.borrow_mut().remove(handle);
        // Drop mount state.
        self.mount_states.remove(handle);
        // Handles are equal across reopens: with the slot cleared,
        // persisted_recall_settings answers None and the setters NotPersisted,
        // as for no installed estate, and the settings in force return to
        // unset, so the next estate is not served under them. Another
        // estate's slot and settings stay.
        if self.recall_settings_handle == Some(*handle) {
            self.recall_settings_handle = None;
            self.recall_settings = crate::recall_settings::RecallSettings::UNSET;
        }

        // Telemetry: emit mount-state transition to unmounted.
        // Emitted after all registry cleanup so the closed state is authoritative.
        let estate_id_str = uuid_to_str(&handle.estate_uuid);
        glk_emit!(metric_names::MOUNT_STATE_TRANSITION, 1.0, {
            let mut tags = HashMap::new();
            tags.insert("estate_id".to_string(), estate_id_str);
            tags.insert("state".to_string(), "unmounted".to_string());
            tags
        });

        Ok(())
    }
}
