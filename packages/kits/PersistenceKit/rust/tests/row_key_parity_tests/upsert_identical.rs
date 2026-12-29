// codechi:test zit
//! Control: an upsert with identical values still records a change.

use persistence_kit::StorageEvent;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_keyed::*;

// ---- upsert_with_identical_values_still_records_change (control) ----

/// Control: an upsert that writes the stored values unchanged still records its
/// change. The statement is ON CONFLICT DO UPDATE, so it records one Update keyed by
/// the stored `row_id`.
fn check_upsert_identical_values(target: &Target, shape: Shape, form: Form, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} stored row_id {form:?} upserted with identical values", target.label);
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
        &format!("{label}: upsert the same values"),
        in_path(&*storage, target.path, |rows| {
            rows.upsert(&table, row(Some(form.value()), "n", "x"), &name_conflict())
        }),
    );
    let upserted = changes_after(&rx, 1);
    expect_changes(
        failures,
        &format!("{label}: the upsert change"),
        &upserted,
        &[(StorageEvent::Update, Some(key))],
    );
    close(&*storage, &label, failures);
}

// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn upsert_with_identical_values_still_records_change() {
    upsert_identical_checks(targets("upsert_with_identical_values_still_records_change"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn upsert_with_identical_values_still_records_change_in_transaction() {
    upsert_identical_checks(transaction_targets(
        "upsert_with_identical_values_still_records_change_in_transaction",
    ));
}

/// Control for `upsert_that_changes_nothing_records_no_change`: the same statement
/// shape with the stored values written unchanged records one Update.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one.
fn upsert_identical_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for shape in shapes_for(&target) {
            for form in Form::ALL {
                check_upsert_identical_values(&target, shape, form, &mut failures);
            }
        }
    }
    report(&failures);
}
