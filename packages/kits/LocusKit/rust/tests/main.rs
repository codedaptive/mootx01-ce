// The unit-group test program for the crate. Every test file at this
// directory's top level is a module of this program, so a change relinks one program, and the shared
// Rust cache holds one copy of the kit stack for these tests. Integration tests
// live in tests/integration/main.rs (GROUP=integration) and validation tests in
// tests/validation/main.rs (GROUP=validation).
// Run one file's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`.
// A new test file is added here as `mod <file>;`; autotests is off in the
// manifest, so a file that is not listed does not run.

mod active_tunnels_by_kind;
mod adjective_bitmap_conformance;
mod adjective_fail_closed_decode_tests;
mod atomic_conflict_proposal_batch_tests;
mod atomic_conflict_proposal_tests;
mod bounded_scan_widening;
mod capture_batch_foreign_write_tests;
mod capture_now_tests;
mod canonical_payload_conformance;
mod chunked_id_batch_tests;
mod declared_side_schemas_tests;
mod corrupt_readback_tests;
mod draw_audit_stamp_tests;
mod drawer_fingerprint_conformance;
mod drawer_id_lookup_shared;
mod drawer_store_forwarding_tests;
mod drawer_store_sqlite;
mod encoder_model_row_active_flag_tests;
mod encoder_model_store_tests;
mod fact_derivation_acceptance_source_tests;
mod fact_extraction_rejected_race_tests;
mod fact_extractor_model_row_active_flag_tests;
mod fact_extractor_model_store_tests;
mod fact_identity_refresh_state_tests;
mod fact_review_accept_conformance;
mod fact_source_regrade_tests;
mod filter_negation_tier_tests;
mod frozen_legacy_fact_tests;
mod get_drawers_at;
mod guardian_pair_parity_tests;
mod id_lookup_both_spellings;
mod id_scoped_recall;
mod inbound_erased_drawer_guard_tests;
mod inbound_sync_tests;
mod inventory_snapshot_decode_tests;
mod json_float_parse_conformance;
mod kg_fact_audit_gate_tests;
mod kg_fact_review_tests;
mod kg_fact_vectors_indexed_tests;
mod linked_sqlite_engine_tests;
mod locuskit_telemetry_tests;
mod lp0_vectors;
mod manifest_rows_tests;
mod model_store_block_handle_tests;
mod occupied_lineage_ids_tests;
mod operational_bitmap_conformance;
mod open_current_refusal;
mod open_current_support;
mod outline_proof_tests;
mod p11_fact_query_tests;
mod postgres_live_tests;
mod proposal_digest_conformance;
mod provenance_bitmap_conformance;
mod r122_reader_agreement_tests;
mod read_up_reader_axis_tests;
mod recall_pruning_tests;
#[cfg(feature = "test-seams")]
mod recall_tie_order;
mod room_read_tie_break;
mod s241_legacy_regression_tests;
mod s241_proposal_filing_tests;
mod open_current_pre_release;
mod scratch_dir_tests;
mod sensitivity_ceiling_conformance;
mod sensitivity_inheritance_tests;
mod sensitivity_outbound_tests;
mod sensitivity_tier_cleanup_tests;
mod source_mutation_batch_tests;
mod state_liveness_sweep_tests;
#[cfg(feature = "test-seams")]
mod storage_error_typed_tests;
mod store_impls_define_trait_defaults;
mod storage_wrapper_forwarding;
mod subject_representation_tests;
mod template_mask_tests;
mod temporal_reads_tests;
mod text_key_collation_index_tests;
mod tunnel_access_tests;
#[cfg(feature = "test-seams")]
mod tunnel_audit_tests;
mod tunnel_lifecycle_undeclared_raw;
mod tunnel_read_order;
mod tunnel_state_counts_tests;
mod twenty_row_estate_fixture;
mod wing_scoped_recall;

// Shared fixtures, not test files of their own.
mod serial;
mod scratch;
mod store_impls_define_trait_defaults_support;
mod support {
    pub mod fixed_clock;
    pub mod swift_spelled_tree;
}
