// Integration group: tests needing real files, real databases or real time.
// Modules are listed here because autotests is disabled.
#[path = "../common/mod.rs"]
mod common;
#[path = "../conformance/mod.rs"]
mod conformance;
#[path = "../postgres_reset_estate.rs"]
mod postgres_reset_estate;
mod audit_table_exists_tests;
mod audit_table_exists_pg_tests;
mod bulk_write_durability_tests;
mod bulk_write_tests;
mod bulk_write_unwind_support;
mod bulk_write_unwind_tests;
mod cache_temp_store_tests;
mod checkpoint_wal_support;
mod checkpoint_wal_tests;
mod database_has_user_tables_pg_tests;
mod in_list_tests;
mod persistencekit_program_support;
mod persistencekit_program_open_tests;
mod persistencekit_program_migrate_tests;
mod persistencekit_program_transact_tests;
mod read_snapshot_activate_tests;
mod read_snapshot_isolation_tests;
mod restore_estate_install_key_tests;
mod replaced_file_close_support;
mod replaced_file_close_tests;
mod replaced_shard_close_tests;
mod replaced_file_bulk_restore_close_tests;
mod with_indices_dropped_support;
mod with_indices_dropped_refusals_tests;
mod with_indices_dropped_registration_tests;
mod with_indices_dropped_failures_tests;
mod with_indices_dropped_nesting_tests;
mod with_indices_dropped_unwind_tests;
mod index_collation_live_pg_tests;
mod lenient_scan_skip_summary_support;
mod pg_lenient_scan_skip_summary_tests;
mod sqlite_lenient_scan_skip_summary_tests;
mod journal_size_limit_tests;
#[cfg(unix)]
mod maintenance_volume_available_bytes_support;
#[cfg(unix)]
mod maintenance_volume_available_bytes_tests;
mod sqlcipher_engine_version_file_tests;
mod sqlite_current_schema_version_strict_tests;
mod sqlite_synchronous_tests;
mod sqlite_snapshot_hlc_order_support;
mod sqlite_snapshot_hlc_order_tests;
mod sqlite_new_open_busy_timeout_tests;
mod sqlite_integer_row_key_tests;
mod sqlite_header_lock_tests;
mod sqlite_open_classification_tests;
mod unobserved_update_tests;
mod transaction_ended_pre_read_tests;
mod sqlite_count_grouped_tests;
mod sqlite_is_text_bitmap_cast_tests;
mod sqlite_is_text_check_order_tests;
mod postgres_connection_secret_redaction_support;
mod postgres_connection_secret_redaction_tests;
mod postgres_count_grouped_tests;
mod postgres_is_text_tests;
mod fingerprint_storage_support;
mod sqlite_fingerprint_storage_tests;
mod postgres_fingerprint_storage_tests;
#[path = "../storage_layout_ledger_tests/support.rs"]
mod storage_layout_ledger_support;
mod pg_layout_snapshot;
mod pg_storage_layout_ledger_tests;
#[path = "../storage_layout_ledger_tests/support_existing_store_kits.rs"]
mod existing_store_kits_support;
mod pg_existing_store_kits_tests;
mod sqlite_existing_store_kits_tests;
mod schema_firewall_tests;
mod encryption_mode_off_open_tests;
mod existing_store_open_no_ddl_tests;
mod open_existing_kit_version_tests;
mod declared_version_no_index_step_tests;
mod schema_kit_rename_absent_ledger_support;
mod schema_kit_rename_absent_ledger_tests;
