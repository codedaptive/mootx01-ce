// codechi:test zit
//! K-590: a composite key keys from its first column.

use persistence_kit::{ColumnDeclaration, StorageEvent, TypedValue};
use std::collections::BTreeMap;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_keyed::*;

// ---- composite_key_keys_from_first_column (K-590) ----

/// A composite declared key takes its change key from the first column when that
/// column holds a Uuid value or UUID text (K-590). The first column is `id`.
///
/// The insert's handle and change are keyed by `id`, for every form. Update and
/// delete are checked for the Uuid column only. SQLite's update pre-read keys a
/// declared row only when its first key column is a Uuid value, so a TEXT first
/// column records no update or delete change there (K-481, which this request leaves
/// alone). That would fail the vector for a reason outside this request.
fn check_composite_first_column(target: &Target, form: Form, failures: &mut Vec<String>) {
    let label = format!("{} composite key id {form:?}", target.label);
    let (storage, names) = target.storage();
    let table = names.of(COMPOSITE);
    if !open_keyed(
        &*storage,
        &table,
        vec![
            form.column_named("id"),
            ColumnDeclaration::text("part"),
            ColumnDeclaration::text("v"),
        ],
        &["id", "part"],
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
    let key = row_uuid();

    if let Some(handle) = ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| {
            rows.insert(&table, composite_row(form.value(), "x"))
        }),
    ) {
        expect_eq(failures, &format!("{label}: insert RowHandle.key"), handle.key, key);
    }
    let inserted = changes_after(&rx, 1);
    expect_changes(
        failures,
        &format!("{label}: the insert change"),
        &inserted,
        &[(StorageEvent::Insert, Some(key))],
    );

    if let Form::Uuid = form {
        if let Some(count) = ok(
            failures,
            &format!("{label}: update where part = p"),
            in_path(&*storage, target.path, |rows| {
                rows.update(
                    &table,
                    BTreeMap::from([("v".to_string(), TypedValue::Text("z".to_string()))]),
                    &text_is(&table, "part", "p"),
                )
            }),
        ) {
            expect_eq(failures, &format!("{label}: update count"), count, 1);
        }
        if let Some(count) = ok(
            failures,
            &format!("{label}: delete where part = p"),
            in_path(&*storage, target.path, |rows| {
                rows.delete(&table, &text_is(&table, "part", "p"))
            }),
        ) {
            expect_eq(failures, &format!("{label}: delete count"), count, 1);
        }
        let later = changes_after(&rx, 2);
        expect_changes(
            failures,
            &format!("{label}: the update and delete changes"),
            &later,
            &[(StorageEvent::Update, Some(key)), (StorageEvent::Delete, Some(key))],
        );
    }
    close(&*storage, &label, failures);
}

// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn composite_key_keys_from_first_column() {
    composite_key_keys_from_first_column_checks(targets("composite_key_keys_from_first_column"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn composite_key_keys_from_first_column_in_transaction() {
    composite_key_keys_from_first_column_checks(transaction_targets(
        "composite_key_keys_from_first_column_in_transaction",
    ));
}

/// A composite primary key whose first column holds a Uuid value or UUID text.
/// On every backend, the handle and insert change are keyed by that column's UUID
/// (K-590). The update and delete changes use the same key for the Uuid column.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one.
fn composite_key_keys_from_first_column_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for form in Form::ALL {
            check_composite_first_column(&target, form, &mut failures);
        }
    }
    report(&failures);
}
