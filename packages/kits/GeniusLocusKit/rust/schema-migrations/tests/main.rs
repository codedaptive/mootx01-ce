// One test program for the crate. Every file in this directory is a module of this
// program instead of its own statically linked executable, so a change relinks one
// program, not one per file, and the shared Rust cache holds one copy of the kit stack.
// Run one file's tests with a name filter: `CARGO_TEST_ARGS="<module>::"`. A new test
// file is added here as `mod <file>;`; autotests is off in the manifest, so a file that
// is not listed does not run. A capsule's modules carry `#[cfg(feature = ...)]` on their
// mod line and compile only when that feature is on; the moot-test floor turns them all
// on, and a plain `cargo test` without it compiles them out with no warning.

mod scratch;
mod upgrade_queue;
#[path = "../../../rust/src/test_support/upgrade_recorder.rs"]
mod upgrade_recorder;

// The write-attempt recorder the format-admission tests share with the core kit's test program:
// one file, compiled into this program by path.
#[path = "../../../rust/tests/estate_format_write_log.rs"]
mod estate_format_write_log;
// The decorator that refuses row operations on undeclared tables (S-197's rule,
// test-only, S-220), shared with the core kit's test program by path.
#[path = "../../../rust/tests/undeclared_table_refusal.rs"]
mod undeclared_table_refusal;
// The opening contract on a reopened estate for the upgrade path: the post-prepare
// passes need no capsule; the 1.13 -> 1.14 gate inside carries its own feature gate.
mod reopen_post_prepare_tests;

mod admit_stamp_tests;
mod canonical_payload_convergence_tests;
#[cfg(feature = "migration-floor-1-0")]
mod capsule_admission_refusal_tests;
mod creation_entry_tests;
#[cfg(feature = "migration-v1-15-to-v1-16")]
mod derivation_quality_rank_migration_tests;
#[cfg(feature = "migration-v1-10-to-v1-11")]
mod fact_derivation_migration_tests;
#[cfg(feature = "migration-v1-7-to-v1-8")]
mod fact_extraction_setting_migration_tests;
// Geometry normalization is format-agnostic: runs on ANY plaintext estate with nonzero reserve,
// regardless of migration floor. No feature gate.
mod geometry_normalization;
// The runtime format check refuses a non-current stamp without writing; the explicit offline
// chain is the only conversion. Its upgrade case needs the 1.17 -> 1.18 capsule and the
// 1.18 -> 1.19 stamp hop that ends the chain.
#[cfg(all(feature = "migration-v1-17-to-v1-18", feature = "migration-v1-18-to-v1-19"))]
mod format_check_only_tests;
#[cfg(feature = "migration-v1-16-to-v1-17")]
mod grant_wire_form_migration_tests;
#[cfg(feature = "migration-v1-5-to-v1-6")]
mod index_composition_column_drop_migration_tests;
mod linked_sqlite_engine_tests;
mod matrix_record_migration_tests;
mod matrix_component_upgrade_tests;
mod manifest_preference_fold_tests;
mod migration_chain_error_tests;
// The chain's entry gate (stamp read, floor and ceiling refusals, dispatch from the detected
// version) needs a compiled chain to gate.
#[cfg(feature = "migration-v1-4-to-v1-5")]
mod migration_chain_tests;
#[cfg(feature = "migration-v1-10-to-v1-11")]
mod p03_fact_duty_acceptance_tests;
mod p06_wing_lexicon_migration_tests;
#[cfg(feature = "migration-v1-11-to-v1-12")]
mod p10_lattice_review_apply_tests;
#[cfg(feature = "migration-v1-12-to-v1-13")]
mod p11_fact_canonical_value_migration_tests;
#[cfg(feature = "migration-v1-13-to-v1-14")]
mod p14_derivation_coordination_migration_tests;
#[cfg(all(feature = "migration-v1-8-to-v1-9", feature = "migration-v1-9-to-v1-10"))]
mod preference_seed_migration_tests;
mod recall_time_convergence_tests;
#[cfg(feature = "migration-v1-0-to-v1-1")]
mod scale_qualification;
#[cfg(feature = "migration-v1-0-to-v1-1")]
mod shared_content_migration_tests;
#[cfg(feature = "migration-v1-4-to-v1-5")]
mod storage_ledger_kit_id_migration_tests;
mod template_fact_reprojection_state_sweep;
mod template_fact_reprojection_tests;
#[cfg(feature = "migration-v1-14-to-v1-15")]
mod template_mask_migration_tests;
#[cfg(feature = "migration-v1-17-to-v1-18")]
mod tombstone_shared_rows_migration_tests;
mod typed_fact_identity_rederive_tests;
#[cfg(feature = "migration-v1-6-to-v1-7")]
mod whole_record_float_vacuum_migration_tests;
// The Windows base-directory adoption capsule is base-directory work, not schema work: the old
// base can hold an estate of any format. No feature gate, and the tests fabricate the old base
// in a scratch directory so they run on every host.
mod windows_base_directory_adoption_tests;
// The 1.18 -> 1.19 posture-declaration stamp hop, seen through the offline chain.
// The chain-success tests gate on every hop they need; the current-format and fresh-provision
// tests need no migration feature and compare the stamp with the 1.19 literal.
mod posture_declaration_stamp_chain_tests;
// The same hop called directly: the no-op, the stamp-only write and all three refusals.
#[cfg(feature = "migration-v1-18-to-v1-19")]
mod posture_declaration_stamp_migration_tests;
mod preference_table_migration_tests;
mod preference_admission_tests;
mod vacuum_pending_tests;
