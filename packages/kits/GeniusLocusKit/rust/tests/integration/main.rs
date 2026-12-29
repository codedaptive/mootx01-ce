// The integration group: tests that join the real GLK, Locus and Corpus
// composition, join real QueueKit and PersistenceKit in memory, or touch real
// directories and links (rule 11), and the recall golden, a long run over many
// real estates. Selected only by GROUP=integration.
mod lattice_off_fixture;
mod fact_extraction_off_support;
mod fact_extraction_off_tests;
mod fact_extraction_duty_tests;
mod fact_vector_pass_census_tests;
mod fact_vector_gives_way_tests;
mod feature_preference_absent_tests;
mod receiver_gate_refusal_helpers;
mod receiver_gate_refusal_support;
mod receiver_gate_refusal_tests;
mod audit_trail_tests;
mod cohort_records_tests;
mod estate_node_tree_tests;
mod topology_change_signature_tests;
mod topology_change_signature_components_tests;
mod topology_change_signature_review_tests;
mod topology_change_signature_refusal_tests;
mod node_tree_support;
mod resolve_drawer_node_names_chest_tests;
mod resolve_drawer_node_names_errors;
mod grant_scope_chest_disclosure_tests;
mod sensitivity_audit_verbs;
mod drain_worker_ownership_tests;
mod corpus_drain_claim_gate_tests;
mod duty_stream_reclaim_tests;
mod duty_scope_batch_gives_way_tests;
mod wire_corpus_rollup_recovery;
mod coalesced_room_rollup_tests;
mod duty_stream_support;
mod encode_owed_cache_sweep_tests;
mod encode_rider_tests;
mod encode_drain_near_realtime_tests;
mod enqueue_missing_drawers_held_gate_tests;
mod enqueue_missing_drawers_tests;
// The encode-intake estate and frame helpers shared with the unit tests, included by path.
#[path = "../encode_intake_support.rs"]
mod encode_intake_support;
mod estate_catalog_under_tree;
mod estate_catalog_under_tree_support;
mod estate_database_identity_tests;
mod fresh_sqlite_estate_reopen_tests;
mod layout_refusal_text;
mod missing_component_ledger;
mod file_selected_conflict_proposal_batch_tests;
mod propose_system_state_tests;
mod finisher_wal_bound_tests;
mod frozen_lazy_store_tests;
mod glk_acceptance_source_install_tests;
mod glk_telemetry_tests;
// The finisher estate, shared with the validation program by path.
mod finisher_estate;
mod import_tail_lsa_budget_tests;
mod mark_container_centroids_dirty_tests;
mod matrix_generation_delete;
mod id_scoped_lexical_lane;
mod wing_scoped_lexical_lane;
// The zero-vector provider the lexical-lane tests share.
mod flat_provider;
mod reindex_max_jobs_seam_tests;
mod provider_train_owed_drain_tests;
mod pay_duty_until_settled_reports_the_settle_tests;
mod retrain_census_race_tests;
mod runtime_lattice_scorer_label_text_tests;
mod subject_backfill_tests;
mod subject_backfill_inadmissible_tests;
mod subject_backfill_wait_tests;
mod tableless_sqlite_classification_tests;
mod wing_lexicon_budget_seam_tests;
mod install_span_encoder_for_testing_tests;
mod load_span_encoder_tests;
mod span_encoder_dead_lane_tests;
mod span_encode_failing_tests;
mod span_encoder_lane_guard_tests;
mod span_write_yields_to_search_tests;
mod watched_span_encoder_tests;
mod coordinator_open_failure_detail_tests;
mod dreaming_queue_hlc_tests;
// Not test files: the setup the span-encoder lane tests share.
mod span_encoder_lane_support;
mod span_encoder_lane_guard_support;
#[path = "../scratch.rs"]
mod scratch;
#[path = "../fixed_directory_resolver.rs"]
mod fixed_directory_resolver;
// The token fixture shared with the unit tests, included by path.
#[path = "../new_database.rs"]
mod new_database;
mod attached_corpus_tests;
// The attached-corpus helper shared with the unit tests, included by path.
#[path = "../attached_corpus.rs"]
mod attached_corpus;
mod register_corpus_mode_guard_tests;
mod duty_queue_refusal_tests;
mod duty_queue_batch_failure_tests;
mod duty_yields_to_foreground_tests;
mod duty_count_yields_to_search_tests;
mod duty_count_fold_and_counts_tests;
mod request_retrain_resident_tests;
mod root_rebuild_before_landed_tests;
mod recall_foreground_gate_tests;
mod recall_trace_queue_reopen;
mod blocking_span_encoder;
mod duty_lock_split_support;
mod duty_lock_split_tests;
mod duty_lock_split_more_tests;
mod facts_backfill_pages_tests;
mod duty_no_foreground_count_tests;
mod calm_schedules_tests;
mod wing_lexicon_refusal_hold_tests;
mod duty_lane_off;
mod no_encoder_batch_tests;
#[allow(dead_code)]
#[path = "../encoder_lane_off_tests/support.rs"]
mod encoder_lane_off_support;
mod scheduler_refusal;
mod sensitivity_audit_stamp_tests;
mod provenance_fail_closed_persistence_tests;
mod p14_federation_retraction_tests;
mod derived_observer_order_tests;
// The P14 peer-pair helpers shared with the unit tests, included by path.
#[path = "../p14_derivation_sync_support.rs"]
mod p14_derivation_sync_support;
// The in-memory signals queue and start time scheduler_refusal reads, shared with the
// unit tests, included by path (its own tests run here too).
#[path = "../scheduler_parity.rs"]
mod scheduler_parity;
mod recall_golden_capture;
// The recall golden's fixture builders, shared with the unit tests, included by path
// (their own tests run here too).
#[path = "../recall_plan_equivalence.rs"]
mod recall_plan_equivalence;
#[path = "../union_best_mmr_parity.rs"]
mod union_best_mmr_parity;
#[path = "../union_best_budget_stages.rs"]
mod union_best_budget_stages;
#[path = "../recall_hybrid_shape_parity.rs"]
mod recall_hybrid_shape_parity;
#[path = "../recall_hybrid_raw_merge_parity.rs"]
mod recall_hybrid_raw_merge_parity;
#[path = "../recall_union_best_raw_reporting_parity.rs"]
mod recall_union_best_raw_reporting_parity;
#[path = "../recall_union_profile_seed_parity.rs"]
mod recall_union_profile_seed_parity;
#[path = "../recall_shape_union_best_parity.rs"]
mod recall_shape_union_best_parity;
#[path = "../recall_shape_signed_weight_parity.rs"]
mod recall_shape_signed_weight_parity;
#[path = "../recall_shape_anti_similar_parity.rs"]
mod recall_shape_anti_similar_parity;
#[path = "../recall_shape_signal_exclusion_parity.rs"]
mod recall_shape_signal_exclusion_parity;
#[path = "../recall_shape_matrix_steer_parity.rs"]
mod recall_shape_matrix_steer_parity;
#[path = "../recall_scored_parity.rs"]
mod recall_scored_parity;
#[path = "../span_rerank_stage_parity.rs"]
mod span_rerank_stage_parity;
#[path = "../cross_encoder_stage_tests.rs"]
mod cross_encoder_stage_tests;
#[path = "../sub_span_scoring_switch.rs"]
mod sub_span_scoring_switch;
