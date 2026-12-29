//! Integration-group program. Whole modules moved from tests/ keep their tests/ paths
//! through #[path], which preserves their names and fixture paths. Files that live in
//! tests/integration/ are declared with a plain `mod`: some are the moved half of a
//! split module (under the unit half's module name), the rest are written here. The
//! helper modules are the files tests/main.rs uses, compiled again into this program,
//! support/fact_extraction_open_estate.rs, which no other test program uses
//! (the lib's src/interface_tools_fact_pass_tests.rs also
//! takes fact_pass_fixtures.rs by #[path]).

// Link the vendored SQLCipher engine even though its crate exports no Rust items.
extern crate sqlcipher;

#[path = "../reexec.rs"]
mod reexec;
#[path = "../scratch/mod.rs"]
mod scratch;
#[path = "../test_support.rs"]
mod test_support;
#[path = "../attached_corpus_support.rs"]
mod attached_corpus_support;
#[path = "../composer_fixture_support.rs"]
mod composer_fixture_support;
#[path = "../support/fact_pass_fixtures.rs"]
mod fact_pass_fixtures;
#[path = "../support/fact_extraction_open_estate.rs"]
mod fact_extraction_open_estate;
#[path = "../support/hermetic_config.rs"]
mod hermetic_config;
#[path = "../support/hermetic_pool.rs"]
mod hermetic_pool;
#[path = "../support/temp_sqlite_path.rs"]
mod temp_sqlite_path;
#[path = "../support/open_transient_mount.rs"]
mod open_transient_mount;
#[path = "../support/double_ids.rs"]
mod double_ids;
#[path = "../support/ping.rs"]
mod ping;
#[path = "../support/expected_line.rs"]
mod expected_line;
#[path = "../dispatch_support.rs"]
mod dispatch_support;
#[path = "../aria_v2_json_import_live_tests.rs"]
mod aria_v2_json_import_live_tests;
#[path = "../maintenance_open_grant_report_tests.rs"]
mod maintenance_open_grant_report_tests;
#[path = "../serve_mount_skip_tests.rs"]
mod serve_mount_skip_tests;
mod mount_skip_report_tests;
mod mount_skip_report_support;
#[path = "../vault_dataset_nonfinite_text_tests.rs"]
mod vault_dataset_nonfinite_text_tests;
#[path = "../aria_v2_vault_reconcile_live_tests.rs"]
mod aria_v2_vault_reconcile_live_tests;
#[path = "../vault_symlink_guard_tests.rs"]
mod vault_symlink_guard_tests;
mod vault_export_stamps_tests;
mod vault_manifest_adoption_tests;
#[path = "../aria_v2_advisory_server_loop_tests.rs"]
mod aria_v2_advisory_server_loop_tests;
mod frozen_postgres_open_tests;
mod frozen_sqlite_rollback_open_tests;
#[path = "../onnx_runtime_load_serve_tests.rs"]
mod onnx_runtime_load_serve_tests;
#[path = "../postgres_error_redaction_tests.rs"]
mod postgres_error_redaction_tests;
mod file_memory_under_live_grant_tests;
mod first_party_write_confirmation_tests;
mod first_party_frozen_posture_tests;
mod first_party_call_support;
mod memory_tool_under_live_grant_tests;
mod read_under_grant_failing_storage;
mod read_under_grant_unaudited_reads_tests;
mod read_under_grant_unaudited_reads_ops_tests;
mod read_under_grant_writer_tests;
mod sensitivity_unlock_tests;
mod aria_v2_review_tunnel_agent_refusal_tests;
mod user_only_wire_tests;
mod public_lane_user_string_tests;
mod user_only_dereference_tests;
mod autonomic_governor_dreaming_tests;
mod drain_checkpoint_tests;
mod duty_gate_tests;
mod dream_refusal_support;
mod dream_after_open_tests;
mod dream_alpha_window_tests;
mod dream_pass_order_tests;
mod dream_rem_reader_tests;
mod dispatch_tests;
mod surface_selection_tests;
mod anomaly_sweep_pass_refusal_tests;
mod pay_dream_duties_refusal_tests;
mod pay_model_batches_refusal_tests;
mod queue_unqueued_encode_owed_tests;
mod estate_host_launch_order_tests;
#[cfg(feature = "test-seams")]
mod estate_host_matrix_refresh_redaction_tests;
mod serve_matrix_refresh_launch_tests;
mod startup_fact_extraction_signal_tests;
mod first_sentence_vector_tests;
mod rendered_span_text_tests;
mod http_server_stop_tests;
mod route_tests;
mod http_head_refusal_tests;
mod http_transport_saturation_tests;
mod http_transport_tests;
mod http_transport_hardening_tests;
mod read_snapshot_bytes_tests;
mod refused_non_estate_keeps_bytes_tests;
mod estate_host_tests;
mod root_rebuild_worker_tests;
mod estate_mount_format_stamp_tests;
mod estate_registry_new_inmemory_over_store_tests;
mod estate_registry_sqlite_created_at_tests;
mod estate_registry_register_provisions_encoder_tests;
mod frozen_http_refusal_tests;
mod frozen_postgres_refusal_line_tests;
mod mcp_number_tokens_tests;
mod serve_environment_startup_tests;
mod mootai_child_argv_zero_tests;
#[cfg(unix)]
mod fact_extractor_install_child_tests;
#[cfg(all(feature = "native-classifier", unix))]
mod lattice_builder_install_child_tests;
#[cfg(feature = "native-classifier")]
mod lattice_classifier_live_tests;
#[cfg(all(feature = "native-recall-compression", unix))]
mod recall_builder_install_child_tests;
#[cfg(all(feature = "native-classifier", unix))]
mod estate_host_install_child_tests;
#[cfg(all(feature = "arctic-selector", unix))]
mod mootai_route_child_tests;
#[cfg(all(feature = "arctic-selector", unix))]
mod onnx_arctic_member_selection_tests;
#[cfg(all(feature = "arctic-selector", unix))]
mod onnx_arctic_selector_contract_tests;
mod gate_liveness_wiring_tests;
mod dispatcher_stop_signal_tests;
mod runtime_stop_signal_tests;
mod fact_pass_json_import_tests;
mod import_retrain_ask_tests;
mod import_replies_before_encode_tests;
mod hash_all_notes_tests;
mod moot_reclassify_fdc_dry_run_tests;
mod file_memory_bench_clock_tests;
#[path = "../fact_extraction_without_package_tests.rs"]
mod fact_extraction_without_package_tests;
mod fact_extraction_without_mootai_tests;
mod fact_extraction_live_proof;
mod fact_extraction_resolve_latch_tests;
mod rebuild_fact_cycle_tests;
mod fact_extraction_early_return_notice_tests;
mod dispatch_instant;
mod vault_reconcile_support;
mod vault_reconcile_admission_instant;
#[path = "../subject_surface_tests/support.rs"]
#[macro_use]
mod support;
#[path = "../subject_surface_tests/debt_enumeration.rs"]
mod debt_enumeration;
mod recall_reward_live_tests;
