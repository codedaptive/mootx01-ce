// codechi:test zit
//! A1: an upsert that changes nothing records no change.

use persistence_kit::{StorageEvent, TypedValue};
use std::collections::BTreeMap;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_keyed::*;

// ---- upsert_that_changes_nothing_records_no_change (A1) ----

/// An upsert that changes nothing records no change (ruling A1). The written values
/// are the conflict column alone, so the statement is ON CONFLICT DO NOTHING.
fn check_upsert_changes_nothing(target: &Target, shape: Shape, form: Form, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} stored row_id {form:?} upserted with name only", target.label);
    let (storage, names) = target.storage();
    let Some(table) = open_table(
        &*storage,
        &names,
        shape,
        Some(form.column().nullable()),
        vec![name_unique_index(&names)],
        &label,
        failures,
    ) else {
        return;
    };
    let Some(rx) = ok(
        failures,
        &format!("{label}: observe"),
        storage.observer().observe(&table, all_events()),
    ) else {
        return;
    };
    let key = row_uuid();

    ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| {
            rows.insert(&table, row(Some(form.value()), "n", "x"))
        }),
    );
    let inserted = changes_after(&rx, 1);
    expect_changes(
        failures,
        &format!("{label}: the insert change"),
        &inserted,
        &[(StorageEvent::Insert, Some(key))],
    );

    ok(
        failures,
        &format!("{label}: upsert name = n only"),
        in_path(&*storage, target.path, |rows| {
            rows.upsert(
                &table,
                BTreeMap::from([("name".to_string(), TypedValue::Text("n".to_string()))]),
                &name_conflict(),
            )
        }),
    );
    let later = changes_after(&rx, 0);
    expect_changes(failures, &format!("{label}: the upsert change"), &later, &[]);
    if let Some(count) = ok(
        failures,
        &format!("{label}: count after the upsert"),
        in_path(&*storage, target.path, |rows| rows.count(&table, None)),
    ) {
        expect_eq(failures, &format!("{label}: one row"), count, 1);
    }
    close(&*storage, &label, failures);
}

// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn upsert_that_changes_nothing_records_no_change() {
    upsert_changes_nothing_checks(targets("upsert_that_changes_nothing_records_no_change"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn upsert_that_changes_nothing_records_no_change_in_transaction() {
    upsert_changes_nothing_checks(transaction_targets(
        "upsert_that_changes_nothing_records_no_change_in_transaction",
    ));
}

/// An upsert whose values are the conflict column alone, against a stored row, which
/// records no change on any backend.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one.
fn upsert_changes_nothing_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for shape in shapes_for(&target) {
            for form in Form::ALL {
                check_upsert_changes_nothing(&target, shape, form, &mut failures);
            }
        }
    }
    report(&failures);
}
