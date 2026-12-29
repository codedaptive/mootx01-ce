// One test executable for the crate. Every file in this directory, and every folder with a
// mod.rs (one child module per subject), is a module of this
// program instead of its own statically linked executable, so a change relinks one
// program, not one per file, and the shared Rust cache holds one copy of the kit stack.
// Run one file's or folder's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
// file or folder is added here as `mod <name>;`; autotests is off in the manifest, so a file that
// is not listed does not run.

mod common;
mod dense_text;
mod drain_time;
mod scratch;
mod serial;
mod shared_rows_retained_index;

mod basis_chunked_persistence_tests;
mod basis_format_gate_tests;
mod basis_owed_status_tests;
mod bm25_conformance_test;
mod bm25_estate_connection_tests;
mod bm25_read_error_tests;
mod bm25_tests;
mod bulk_reembed_tests;
mod bundle_store_tests;
mod chunk_clock_tests;
mod chunk_tests;
mod chunker_tests;
mod content_boundary_tests;
mod content_engine_tests;
mod corpus_basis_persistence_tests;
mod corpus_content_engine_mode_tests;
mod corpus_counts_blob_sentinel_tests;
mod corpus_counts_flush_preservation_tests;
mod corpus_counts_upgrade_tests;
mod corpus_erasure_phase_b_tests;
mod corpus_erasure_tests;
mod corpus_inbound_storage_tests;
mod corpus_index_bitmap_tests;
mod corpus_kit_error_text_tests;
mod corpus_tests;
mod corpuskit_telemetry_tests;
mod counts_integrity_runner_tests;
mod counts_restore_miss_retrain_tests;
mod crash_recovery_reclaim_tests;
mod cross_encoder_effort_tests;
mod declared_reads_gate_tests;
mod default_ensemble_recall_payoff_tests;
mod dense_text_excludes_facts_tests;
mod destroy_recall_ownership_tests;
mod discrimination_signal_tests;
mod drain_timestamp_parity_tests;
mod drain_worker_ownership_tests;
mod dual_text_indexing_tests;
mod estate_clock_tests;
mod float_lane_tests;
mod forward_recording_storage;
mod fusion_tests;
mod hybrid_recall_tests;
mod incremental_centroid_tests;
mod ingest_block_handle_tests;
mod inverted_index_tests;
mod inverted_index_store_shared_tests;
mod keyword_supplement_tests;
mod legacy_corpus_fixture_tests;
mod linked_sqlite_engine_tests;
mod open_never_migrates_tests;
mod pair_scorer_tests;
mod queue_clock_tests;
mod recall_tombstone_filter_tests;
mod record_filed_date_tests;
mod references_for_chunking_tests;
mod reindex_abort_path_tests;
mod reindex_batch_transaction_tests;
mod reindex_latch_dedupe_tests;
mod reindex_latch_tests;
mod reindex_source_reads_tests;
mod reindex_stale_vector_cleanup_tests;
mod ri_storage_payload_tests;
mod scratch_dir_tests;
mod scoped_centroids_tests;
mod shadow_reclaim_guard_engine_tests;
mod shadow_swap_corpus_tests;
mod sharded_import_key_tests;
mod shared_content_characterization_tests;
mod shared_rows_retained_index_tests;
mod shared_vector_store_tests;
mod span_encoder_tests;
mod deadline_contract_encoder_error_tests;
mod spanner_fixture_tests;
mod store_unavailable_context_tests;
mod sub_span_scoring_tests;
mod sync_engine_state_tests;
mod tokenizer_tests;
mod word_ranges_fixture_tests;
mod open_does_no_retrain_tests;
