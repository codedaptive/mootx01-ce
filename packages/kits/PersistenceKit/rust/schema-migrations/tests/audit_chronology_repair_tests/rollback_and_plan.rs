// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology};
use persistence_kit::Storage;

use super::estate_support::historical_estate;
use super::probe_support::covering;
use super::refusal_support::assert_abort_trigger_backend_error_and_rollback;
use super::support::{INDEXES, REPAIR_NOW_MS, TempDb, audit_schema, raw, storage_at};

#[test]
fn abort_after_index_rebuild_rolls_back_index_and_rows() {
    assert_abort_trigger_backend_error_and_rollback("abort", "pk-chrono forced abort");
}

#[test]
fn repair_abort_trigger_append_only_is_backend_error_and_rolls_back() {
    assert_abort_trigger_backend_error_and_rollback("abort_append_only", "pk-chrono append-only abort");
}

#[test]
fn repair_abort_trigger_unique_is_backend_error_and_rolls_back() {
    assert_abort_trigger_backend_error_and_rollback("abort_unique", "pk-chrono UNIQUE abort");
}

#[test]
fn covering_index_plan_is_pinned_for_both_projections() {
    let db = TempDb::new("plan");
    let storage = storage_at(&db.0);
    storage.open(&audit_schema()).expect("ordinary open of a fresh estate");
    let conn = raw(&db.0);
    for (index, columns) in INDEXES {
        assert!(covering(&conn, index, columns), "{index} must be a covering scan");
    }
}

#[test]
fn repair_connection_keeps_double_quoted_strings_off() {
    let db = TempDb::new("dqs");
    historical_estate(&db.0);
    let storage = storage_at(&db.0);
  assert!(!storage.repair_connection_accepts_double_quoted_strings(), "off before the repair");
    repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect("repair");
  assert!(!storage.repair_connection_accepts_double_quoted_strings(), "off after a repair that wrote");
}
