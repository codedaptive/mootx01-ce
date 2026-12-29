// codechi:test zit
//! A keyless row with no `row_id` keeps the S-45 rule.

use persistence_kit::StorageEvent;

use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_inmemory_refusal::*;

/// V6 insert side. A row with no `row_id` gets a non-nil minted key on insert, and
/// the insert change carries that key. The update and delete rules for this shape
/// are pinned by `no_key_column_update_and_delete_fixtures` in the conformance
/// runner.
fn check_no_row_id(target: &Target, shape: Shape, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} no row_id", target.label);
    let (storage, names) = target.storage();
    let Some(table) = open_table(&*storage, &names, shape, None, Vec::new(), &label, failures) else {
        return;
    };
    let Some(rx) = ok(
        failures,
        &format!("{label}: observe"),
        storage.observer().observe(&table, all_events()),
    ) else {
        return;
    };

    if let Some(handle) = ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| rows.insert(&table, row(None, "a", "x"))),
    ) {
        if handle.key.is_nil() {
            failures.push(format!("{label}: insert minted the nil key"));
        }
        let got = changes_after(&rx, 1);
        expect_changes(
            failures,
            &format!("{label}: the insert change"),
            &got,
            &[(StorageEvent::Insert, Some(handle.key))],
        );
    }
    close(&*storage, &label, failures);
}

/// no_key_no_row_id_keeps_s45_rule (V6, insert side).
///
/// A table with no key column and no `row_id` column keeps the S-45 insert rule: the
/// insert mints a non-nil key and announces it. An undeclared table is refused by
/// InMemory. The update and delete rule is pinned by the conformance runner.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one. Each PostgreSQL target creates one database.
// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_no_row_id_keeps_s45_rule() {
    no_row_id_checks(targets("no_key_no_row_id_keeps_s45_rule"));
}

#[test]
fn no_key_no_row_id_keeps_s45_rule_in_transaction() {
    no_row_id_checks(transaction_targets("no_key_no_row_id_keeps_s45_rule_in_transaction"));
}

fn no_row_id_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        if target.kind == Kind::InMemory {
            check_inmemory_undeclared_refused(&target, None, &mut failures);
        } else {
            check_no_row_id(&target, Shape::Undeclared, &mut failures);
        }
        check_no_row_id(&target, Shape::Declared, &mut failures);
    }
    report(&failures);
}
