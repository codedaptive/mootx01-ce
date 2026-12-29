// One test executable for the crate. Every file in this directory is a module of this
// program instead of its own statically linked executable, so a change relinks one
// program, not one per file, and the shared Rust cache holds one copy of the kit stack.
// Run one file's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
// file is added here as `mod <file>;`; autotests is off in the manifest, so a file that
// is not listed does not run.
//
// The modules share one process. A test that changes process-wide state holds
// `serial::global_lock()` for its whole run; synapsekit_telemetry_tests also re-runs
// each test alone in a child process of this program (its module docs say why).

mod serial;

// The probe is the program's global allocator, so it is declared once here and
// the tests that measure allocations call `alloc_probe::measure`.
mod alloc_probe;

mod bulk_ingest_tests;
mod container_vector_write_tests;
mod delete_undecodable_vectors_tests;
mod exact_key_fixtures;
mod exact_key_mutation_tests;
mod float_lane_tests;
mod float_raw_distance_order_tests;
mod float_table_scan_tests;
mod hamming_topk_boundary_ties_tests;
mod has_serving_vectors_tests;
mod hnsw_build_bench;
mod hnsw_build_tests;
mod hnsw_persistence_tests;
mod int8_vec_conformance_tests;
mod model_contiguity_tests;
mod non_finite_vector_write_tests;
mod p02_representation_tests;
mod resident_admission_cap_tests;
mod scan_perf_bench;
mod schema_ledger_preparation_tests;
mod shadow_generation_lifecycle_tests;
mod shadow_generation_nonreissue_tests;
mod shadow_mutation_transaction_tests;
mod shadow_swap_tests;
mod shared_resident_recovery_tests;
mod sidecar_freshness_tests;
mod simhash_provider_tests;
mod span_vectors_tests;
mod store_block_handle_tests;
mod synapsekit_error_tests;
mod synapsekit_telemetry_tests;
mod undecodable_rows_tests;
mod vector_keys_tests;
mod vector_positions_tests;
mod vector_store_postgres_migration_tests;
mod vector_store_tests;
