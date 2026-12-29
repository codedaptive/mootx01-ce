// Files share one process; use serial::shared()/serial::capture()/serial::exclusive() for Intellectus.
// Run one file's tests with `CARGO_TEST_ARGS="<module>::"` through make.
// Add every new test file here as `mod <file>;`: autotests is disabled, so
// unlisted files do not run.

mod serial;

mod branch_ops_tests;
mod caller_session_id_tests;
mod caller_time_telemetry_tests;
mod composition_grid_sync;
mod distillation_lens_conformance;
mod dream_metrics_parity_tests;
mod dreaming_alpha_declared_suppression_tests;
mod dreaming_alpha_gate_tests;
mod dreaming_beta_last_seen_tests;
mod dreaming_beta_tests;
mod dreaming_omega_tests;
mod dreaming_state_save_gate_public_tests;
mod dreaming_state_save_gate_test_support;
mod dreaming_theta_tests;
mod dreaming_theta_proposed_keys_tests;
mod dreaming_theta_declared_suppression_tests;
mod dreaming_think_emit_tests;
mod estate_performance_health_duty_tests;
mod governor_default_session_id_tests;
mod governor_estate_tag_tests;
mod governor_gc_sweep_tests;
mod governor_graph_analytics_support;
mod governor_graph_analytics_tests;
mod governor_graph_centrality_gate_tests;
mod governor_hardening_tests;
mod governor_health_duty_wiring_tests;
mod governor_hnsw_reclaim_tests;
mod governor_injected_clock_tests;
mod governor_session_id_tests;
mod governor_signals_lane_tests;
mod governor_stop_tests;
mod graph_centrality_cap_constant_tests;
mod graph_centrality_cap_tests;
mod hmm_extractor_conformance;
mod hnsw_maintenance_seam_tests;
mod hybrid_recall_chest_diversity;
mod hybrid_recall_preference_read;
mod lens_conformance;
mod maintenance_duty_error_tests;
mod maintenance_scan_error_tests;
mod neuronkit_telemetry_tests;
mod preference_cap_records_tests;
mod preference_cap_test_support;
mod preference_window_conformance_tests;
mod recall_tombstone_filter;
mod recall_tuning_composition_tests;
mod reduction_candidate_from_hit_tests;
mod reduction_conformance;
mod rem_alpha_reward_window_epoch_ms_tests;
mod rem_alpha_reward_window_tests;
mod run_cycle_for_kind_tests;
mod scoped_basis_cadence_tests;
mod theta_alpha_baseline_ordering_tests;
mod topology_snapshot_growth_tests;
