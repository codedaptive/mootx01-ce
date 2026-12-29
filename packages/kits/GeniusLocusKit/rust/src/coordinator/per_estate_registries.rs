//! The coordinator's per-estate registries, named for the close-completeness
//! test (`tests/estate_close_completeness/registries.rs`). `registries` destructures
//! `EstateCoordinator` with no `..`, so with test seams on, a new field fails to
//! compile until it is listed here, under `registries` (a map or set keyed by
//! `EstateHandle`, or a slot holding one `EstateHandle`) or under `others` with
//! the reason it is not one.
#![cfg(any(test, feature = "test-seams"))]

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::BuildHasher;

use super::EstateCoordinator;
use crate::handle::EstateHandle;

/// A map or set keyed by `EstateHandle`, or a slot holding one `EstateHandle`.
trait HoldsHandle {
    fn holds(&self, handle: &EstateHandle) -> bool;
}

impl<V, S: BuildHasher> HoldsHandle for HashMap<EstateHandle, V, S> {
    fn holds(&self, handle: &EstateHandle) -> bool {
        self.contains_key(handle)
    }
}

impl<S: BuildHasher> HoldsHandle for HashSet<EstateHandle, S> {
    fn holds(&self, handle: &EstateHandle) -> bool {
        self.contains(handle)
    }
}

impl HoldsHandle for Option<EstateHandle> {
    fn holds(&self, handle: &EstateHandle) -> bool {
        self.as_ref() == Some(handle)
    }
}

impl<T: HoldsHandle> HoldsHandle for RefCell<T> {
    fn holds(&self, handle: &EstateHandle) -> bool {
        self.borrow().holds(handle)
    }
}

/// Destructures `$this` with every field named and no `..`, and returns the
/// fields listed under `registries` as `(field name, field)`.
macro_rules! classify {
    ($this:expr;
     registries { $($(#[$rm:meta])* $r:ident,)* }
     others { $($(#[$om:meta])* $o:ident,)* }) => {{
        let EstateCoordinator { $($(#[$rm])* $r,)* $($(#[$om])* $o: _,)* } = $this;
        let mut registries: Vec<(&'static str, &dyn HoldsHandle)> = Vec::new();
        $($(#[$rm])* registries.push((stringify!($r), $r));)*
        registries
    }};
}

impl EstateCoordinator {
    /// The field name of every per-estate registry.
    #[doc(hidden)]
    pub fn declared_registry_names(&self) -> Vec<&'static str> {
        self.registries().into_iter().map(|(name, _)| name).collect()
    }

    /// The per-estate registries that hold an entry for `handle`.
    #[doc(hidden)]
    pub fn resident_registries(&self, handle: &EstateHandle) -> Vec<&'static str> {
        self.registries()
            .into_iter()
            .filter(|(_, registry)| registry.holds(handle))
            .map(|(name, _)| name)
            .collect()
    }

    fn registries(&self) -> Vec<(&'static str, &dyn HoldsHandle)> {
        classify!(self;
            registries {
                registry, estate_open_flags, recall_stores, grant_stores, scope_vaults, corpus_kits,
                encode_owed_cache, derived_rebuild_depth, derived_rebuild_generations,
                derived_rebuild_progress, rebuild_progress_observers,
                centroid_rebuild_progress_observers, deferred_fact_vectors, serve_transports,
                subject_producers, subject_backfill_waits, vector_stores, corpus_index_states,
                span_encoders, span_encoder_lanes, bulk_span_encoders, encoder_lane_off_logged, fact_extractors,
                local_execution_input_providers, preferred_worker_configurations,
                fact_extractor_recipe_ids, lattice_scorers, fact_qualifiers,
                fact_qualification_policies, fact_qualification_languages, span_rerank_sources,
                pair_scorers, bulk_pair_scorers, mount_states, audit_logs, matrix_tiers,
                matrix_refresh_workers, matrix_frozen_handles, graph_caches, preference_stores,
                node_topology_providers, node_stores, storages, sync_engines, dreaming_queues,
                duty_queued, pending_retrain_reasons, duty_claim_leases, last_reindex_completed, duty_limits,
                duty_census, anomaly_sweep_owed, fact_vector_cursors, retired_fact_sweep_cursors,
                facts_backfill_cursors,
                fact_vector_passes, recall_fetch_caches, recall_generations,
                last_recall_read_counts, retrain_entry_census_cursors, room_rollup_watches,
                recall_trace_write_calm,
                #[cfg(test)]
                receiver_acceptance_decisions,
                // One coordinator-wide slot naming the estate whose recall
                // settings are installed.
                recall_settings_handle,
                #[cfg(feature = "developer")]
                signal_logs,
            }
            others {
                // Keyed by a branch id, not an estate handle.
                branches,
                // Coordinator-wide settings, clocks and serials, used for every estate.
                identity_folder, owed_clock, span_encoder_maker, pair_scorer_maker, derived_rebuild_generation_serial,
                duty_checkpoint_wal_pages, retraining_budget_override, encoder_compute_units,
                recall_settings, model_directory_resolver, runtime_accounting_context,
                cross_encoder_timings, wing_lexicon_budget, reindex_max_jobs, sub_span_window_budget,
                lexical_depth, migration_fault_token, fact_vector_pass_serial,
                foreground_gate,
                // Coordinator-wide counters, read by tests.
                owed_count_calls, anomaly_sweep_room_listings, centroid_rows_read,
                centroid_bytes_read, centroid_bytes_written, encoder_lane_off_lines,
                // Test seams: single values a test injects, not keyed by a handle.
                centroid_commit_losses_for_tests, centroid_dirty_marker_rivals_for_tests,
                reindex_pass_start_hook_for_tests,
                test_force_vector_hamming_error,
                test_force_embed_error, test_force_pool_get_drawers_error,
                test_force_recall_trace_enqueue_error, test_force_recall_trace_insert_error,
                test_force_recall_trace_ack_loss,
                #[cfg(test)]
                receiver_acceptance_fault,
            }
        )
    }
}
