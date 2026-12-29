// codechi:test zit
//! open_existing on InMemory: the registration rules.

use persistence_kit::schema_migrations_seam::inmemory_run_admitted_ladder;
use persistence_kit::Storage;
use super::support::*;
use super::support_registration::*;
use super::support_assertions::*;

// ─────────────────────────────────────────────────────────────────
// InMemory
// ─────────────────────────────────────────────────────────────────

/// `open_existing` of the declaration already open on the same instance succeeds
/// and changes nothing. The row and the version stay as they were.
#[test]
fn inmemory_open_existing_on_the_same_instance_changes_nothing() {
    let storage = inmemory();
    storage.open(&legacy_at(3)).expect("kit legacy opens at 3");
    storage.row_store().insert("legacy", seed_row()).expect("the seed row inserts");

    storage.open_existing(&legacy_at(3)).expect("the same declaration re-registers");

    assert_eq!(storage.current_schema_version_for(KIT), Ok(3), "the version stays at 3");
    assert_body_decodes_as_text(&storage);
}

/// A ledger at version 2 refuses a declaration at version 3.
#[test]
fn inmemory_open_existing_refuses_a_ledger_at_another_version() {
    let storage = inmemory();
    assert_ledger_mismatch_refused(&storage);
}

/// A declared table the store lacks is refused.
#[test]
fn inmemory_open_existing_refuses_a_declared_table_the_estate_lacks() {
    let storage = inmemory();
    assert_missing_table_refused(&storage);
}

/// A declared column whose type differs from the stored one is refused.
#[test]
fn inmemory_open_existing_refuses_a_column_whose_type_differs() {
    let storage = inmemory();
    assert_column_type_mismatch_refused(&storage);
}

/// After `open_existing`, `legacy` is present. A later hop under kit `legacy` at
/// version 4 that drops it leaves it absent.
#[test]
fn inmemory_open_existing_then_a_later_hop_drops_the_table() {
    let storage = inmemory();
    storage.open(&legacy_at(3)).expect("kit legacy opens at 3");
    storage.open_existing(&legacy_at(3)).expect("the same declaration re-registers");
    assert_later_hop_drops_the_registered_table(&storage, inmemory_run_admitted_ladder);
}
