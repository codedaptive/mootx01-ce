// codechi:test zit
//! K-591: an update carries the post-update key.

use persistence_kit::{Column, ColumnDeclaration, StorageEvent, StoragePredicate, TypedValue};
use std::collections::BTreeMap;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_keyed::*;

// ---- update_carries_post_update_key (K-591) ----

/// Update rewrites a single declared primary key (K-591; the InMemory sibling).
///
/// The row with `id` = `before` has `id` rewritten to `after`. The update's change
/// must announce `after`, the post-update key (B-11). The insert announces `before`.
fn check_update_rewrites_primary_key(target: &Target, failures: &mut Vec<String>) {
    let label = format!("{} primary key id rewritten", target.label);
    let (storage, names) = target.storage();
    let table = names.of(KEYED);
    if !open_keyed(
        &*storage,
        &table,
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("v")],
        &["id"],
        &label,
        failures,
    ) {
        return;
    }
    let Some(rx) = ok(
        failures,
        &format!("{label}: observe"),
        storage.observer().observe(&table, all_events()),
    ) else {
        return;
    };
    let before = row_uuid();
    let after = other_uuid();

    ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| rows.insert(&table, keyed_row(before, "x"))),
    );
    if let Some(count) = ok(
        failures,
        &format!("{label}: update where id = before"),
        in_path(&*storage, target.path, |rows| {
            rows.update(
                &table,
                BTreeMap::from([("id".to_string(), TypedValue::Uuid(after))]),
                &StoragePredicate::Eq(Column::new(&table, "id"), TypedValue::Uuid(before)),
            )
        }),
    ) {
        expect_eq(failures, &format!("{label}: update count"), count, 1);
    }
    let got = changes_after(&rx, 2);
    expect_changes(
        failures,
        &format!("{label}: changes"),
        &got,
        &[
            (StorageEvent::Insert, Some(before)),
            (StorageEvent::Update, Some(after)),
        ],
    );
    close(&*storage, &label, failures);
}

/// Update rewrites the `row_id` of a table with no declared key (S-55, K-591). The
/// insert announces `before`, the row's `row_id`, and the update, which rewrites
/// `row_id` to `after`, must announce `after`.
fn check_update_rewrites_row_id(target: &Target, shape: Shape, form: Form, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} row_id {form:?} rewritten", target.label);
    let (storage, names) = target.storage();
    let Some(table) = open_table(&*storage, &names, shape, Some(form.column()), Vec::new(), &label, failures)
    else {
        return;
    };
    let Some(rx) = ok(
        failures,
        &format!("{label}: observe"),
        storage.observer().observe(&table, all_events()),
    ) else {
        return;
    };
    let before = row_uuid();
    let after = other_uuid();

    ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| {
            rows.insert(&table, row(Some(form.value_of(before)), "a", "x"))
        }),
    );
    if let Some(count) = ok(
        failures,
        &format!("{label}: update where name = a"),
        in_path(&*storage, target.path, |rows| {
            rows.update(
                &table,
                BTreeMap::from([("row_id".to_string(), form.value_of(after))]),
                &name_is(&table, "a"),
            )
        }),
    ) {
        expect_eq(failures, &format!("{label}: update count"), count, 1);
    }
    let got = changes_after(&rx, 2);
    expect_changes(
        failures,
        &format!("{label}: changes"),
        &got,
        &[
            (StorageEvent::Insert, Some(before)),
            (StorageEvent::Update, Some(after)),
        ],
    );
    close(&*storage, &label, failures);
}

// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn update_carries_post_update_key() {
    update_carries_post_update_key_checks(targets("update_carries_post_update_key"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn update_carries_post_update_key_in_transaction() {
    update_carries_post_update_key_checks(transaction_targets(
        "update_carries_post_update_key_in_transaction",
    ));
}

/// (a) a single UUID primary key rewritten by update, and (b) a `row_id` rewritten by
/// update, on a table with no declared key. A rewritten key must announce the
/// post-update value. On SQLite the change carries the pre-update key, and on
/// InMemory the change carries the storage slot key that the insert minted.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one.
fn update_carries_post_update_key_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        check_update_rewrites_primary_key(&target, &mut failures);
        for shape in shapes_for(&target) {
            for form in Form::ALL {
                check_update_rewrites_row_id(&target, shape, form, &mut failures);
            }
        }
    }
    report(&failures);
}
