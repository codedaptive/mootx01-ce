mod audit_table_exists_pg_tests;
mod pg_layout_hop_reject_mutation_tests;
mod pg_layout_snapshot;
mod pg_storage_layout_ledger_tests;
mod pg_support;
mod pg_upgrade_tests;
mod upgrade_storage_layout_pg_tests;
mod upgrade_storage_layout_tests;
mod postgres_archive_schemas;
mod postgres_audit_layout;
#[path = "../support.rs"]
mod support;
mod sqlite_support;
mod repair_audit_chronology_gate_tests;
mod sqlite_layout_gate_tests;
mod sqlite_audit_qid_open_tests;
mod sqlite_long_name_audit_support;
mod sqlite_long_name_audit_tests;
mod sqlite_long_name_audit_rollback_tests;
mod sqlite_audit_reason_migrate_tests;
mod sqlite_migrate_hlc_columns_tests;
mod sqlite_migrate_packed_index_drop_tests;

#[path = "../admitted.rs"]
mod admitted;
#[path = "../../../tests/common/mod.rs"]
mod common;
#[path = "../../../tests/integration/with_indices_dropped_support.rs"]
mod with_indices_dropped_support;
mod sqlite_reopen_same_version_tests;
mod sqlite_span_delete_plan_tests;
mod with_indices_dropped_migrations;
mod next_version_schema;
#[path = "../migrate_schema_contract_support.rs"]
mod migrate_schema_contract_support;
mod migrate_schema_contract_tests;
mod migrate_schema_creates_tests;
mod migrate_schema_declared_version_no_index_step_tests;
mod schema_ladder_gate_tests;

mod pg_archive_rollback_tests;
