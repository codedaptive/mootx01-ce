mod schema_upgrade_admission_tests;
mod support;
mod historical_fixtures;
mod audit_chronology_repair_tests;
mod dqs_support;
mod open_dqs;
mod migration_timestamps;
mod sqlite_layout_support;
mod sqlite_layout;
mod repair_before_activate;

#[path = "../../tests/common/mod.rs"]
mod common;
#[path = "../../tests/postgres_reset_estate.rs"]
mod postgres_reset_estate;
mod admitted;
mod ladder_hole_tests;
mod kit_id_validation_tests;
mod schema_kit_rename_tests;
mod index_after_ladder_tests;
mod postgres_storage_parity;
mod drop_owner_tests;
mod migrate_failure_reopened_declarations;
mod schema_registration_tests;
mod migrate_cache_eviction_tests;
mod foreign_write_gate_tests;
mod current_schema_version_in_transaction_tests;
mod rebuild_table_tests;
mod migrate_cache_eviction_pg_tests;
mod drop_table_owner_tests;
mod s50_rollback_declarations;
mod open_existing_tests;
mod table_exists_tests;
mod update_carries_row_tests;
mod admission_open_tests;
mod postgres_estate_reopen;
mod dqs_off_tests;
mod open_atomically_tests;
#[path = "../../tests/conformance/ladder.rs"]
mod ladder;
#[path = "../../tests/conformance/schema_open.rs"]
mod schema_open;
#[path = "../../tests/conformance/support.rs"]
mod conformance_support;
#[path = "../../tests/storage_layout_ledger_tests/support.rs"]
mod ledger_support;
mod ladder_conformance;
mod migrate_schema_contract_support;
mod migrate_schema_contract_tests;
