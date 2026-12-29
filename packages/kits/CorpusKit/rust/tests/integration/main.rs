// The integration group joins real storage, indexing and recall units.
// The unit program's serial locks; this program uses only `shared_lock`.
#[path = "../serial/mod.rs"]
#[allow(dead_code)]
mod serial;
#[path = "../scratch/mod.rs"]
mod scratch;
// The unit program's drain-timestamp instants, texts and record helpers.
#[path = "../drain_time/mod.rs"]
mod drain_time;
// The unit program's dense-text recording provider, record source and engine opener.
#[path = "../dense_text/mod.rs"]
mod dense_text;
// The unit program's SQLite opener and checkpoint index fixtures.
#[path = "../shared_rows_retained_index/mod.rs"]
mod shared_rows_retained_index;
// The unit program's profile store helpers: components, then the version-only profile.
#[path = "../common/schema_store.rs"]
mod schema_store;
// The unit program's sync engine state fixtures: estate, trainable spy models and erasure helpers.
#[path = "../sync_engine_state_tests/fixtures.rs"]
#[allow(dead_code)]
mod sync_engine_state_fixtures;

mod bundle_store_postgres_tests;
mod migrate_recording_storage;
mod row_recording_storage;
mod open_writes_nothing_fixtures;
mod open_writes_nothing_tests;
mod open_does_no_retrain_queue_tests;
mod provider_train_owed_tests;
mod open_current_registers_without_migrate_tests;
mod raw_connection;
mod sqlite_storage;
mod store_open_for_storage_tests;
mod bm25_overlay_tests;
mod inverted_index_store_shared;
mod bm25_ledger_tests;
mod bm25_rebuild_duty_tests;
mod bm25_aside_catch_up_tests;
mod batches;
mod store;
mod store_lifecycle;
mod basis_format_gate_sqlite_tests;
mod basis_load_during_publish_tests;
mod basis_publication_busy_tests;
mod bundle_store_shared_vector_tests;
mod content_drain_claim_limit_tests;
mod content_engine_lane1_reconcile_tests;
mod corpus_counts_delete_all_tests;
mod corpus_on_encoded_drain_clock_tests;
mod lane_one_writer_sqlite_tests;
mod killed_retrain_basis_tests;
mod reindex_basis_publish_seam_tests;
mod reindex_pass_gate_tests;
mod settle_gate_recheck_tests;
mod train_settle_gate_tests;
mod setup;
mod settle_young_slots_only_tests;
mod settle_uncovered_slot_tests;
mod first_ingest_gate_tests;
mod corpus_erasure_phase_b_tests;
mod dense_text_drain_tests;
mod drain_clock_on_encoded_tests;
mod claim_gate_stand_in;
mod claim_window;
mod drain_claim_gate_tests;
mod drain_claim_gate_claim_window_tests;
mod drain_claim_gate_settle_tests;
mod drain_claim_gate_owed_settle_tests;
mod drain_claim_gate_corpus_holder_tests;
mod drain_release_tests;
mod maximum_limit_recall_tests;
#[cfg(feature = "standalone-passages")]
mod passage_young_basis_settle_tests;
mod shared_rows_undecodable_open_tests;
mod sync_engine_state_erasure_generation_tests;
