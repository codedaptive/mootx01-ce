#[path = "../../../tests/scratch/mod.rs"]
mod scratch;
#[path = "../../../tests/shared_rows_retained_index/mod.rs"]
mod shared_rows_retained_index;
#[path = "../../../tests/legacy_corpus_fixture_tests.rs"]
mod legacy_corpus_fixture_tests;
mod support;
mod upgrade_support;
mod counts_support;
mod refusing_queue_backend;
mod basis_upgrade_tests;
mod component_ledger_tests;
mod frozen_split_tests;
mod counts_convergence_tests;
mod counts_hop_tests;
mod legacy_profile_ladder_end_tests;
mod upgrade_corpus_schema_tests;
mod open_below_current_postgres_tests;
mod shared_rows_retained_index_tests;
mod wrapped_store_tests;
