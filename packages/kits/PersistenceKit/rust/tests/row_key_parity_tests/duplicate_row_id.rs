// codechi:test zit
//! Two inserts with one `row_id` both land, keyed by that `row_id`.

use persistence_kit::StorageEvent;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;

/// V3. Two inserts of the same `row_id` both succeed on a table with `primaryKey:
/// []`, because no key column makes them collide. Each insert announces `row_id`.
/// A matching update then emits one change per row, each keyed `row_id`, and so does
/// a matching delete.
fn check_duplicate_row_id(target: &Target, form: Form, failures: &mut Vec<String>) {
    let label = format!("{} duplicate row_id {form:?}", target.label);
    let (storage, names) = target.storage();
    let Some(table) =
        open_table(&*storage, &names, Shape::Declared, Some(form.column()), Vec::new(), &label, failures)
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
    let key = row_uuid();

    for value in ["x", "y"] {
        if let Some(handle) = ok(
            failures,
            &format!("{label}: insert v = {value}"),
            in_path(&*storage, target.path, |rows| {
                rows.insert(&table, row(Some(form.value()), "a", value))
            }),
        ) {
            expect_eq(failures, &format!("{label}: insert v = {value} RowHandle.key"), handle.key, key);
        }
    }
    let inserted = changes_after(&rx, 2);
    expect_changes(
        failures,
        &format!("{label}: the two inserts"),
        &inserted,
        &[(StorageEvent::Insert, Some(key)), (StorageEvent::Insert, Some(key))],
    );

    if let Some(count) = ok(
        failures,
        &format!("{label}: update where name = a"),
        in_path(&*storage, target.path, |rows| {
            rows.update(&table, set_v("z"), &name_is(&table, "a"))
        }),
    ) {
        expect_eq(failures, &format!("{label}: update count"), count, 2);
    }
    let updated = changes_after(&rx, 2);
    expect_changes(
        failures,
        &format!("{label}: the update"),
        &updated,
        &[(StorageEvent::Update, Some(key)), (StorageEvent::Update, Some(key))],
    );

    if let Some(count) = ok(
        failures,
        &format!("{label}: delete where name = a"),
        in_path(&*storage, target.path, |rows| rows.delete(&table, &name_is(&table, "a"))),
    ) {
        expect_eq(failures, &format!("{label}: delete count"), count, 2);
    }
    let deleted = changes_after(&rx, 2);
    expect_changes(
        failures,
        &format!("{label}: the delete"),
        &deleted,
        &[(StorageEvent::Delete, Some(key)), (StorageEvent::Delete, Some(key))],
    );
    close(&*storage, &label, failures);
}

/// no_key_duplicate_row_id_inserts_both_keyed_by_row_id (V3).
///
/// Two inserts of one `row_id` into a `primaryKey: []` table both succeed on every
/// backend. Each insert, and then the update and the delete that match both rows,
/// announce `row_id` once per row.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one. Each PostgreSQL target creates one database.
// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_duplicate_row_id_inserts_both_keyed_by_row_id() {
    duplicate_row_id_checks(targets("no_key_duplicate_row_id_inserts_both_keyed_by_row_id"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_duplicate_row_id_inserts_both_keyed_by_row_id_in_transaction() {
    duplicate_row_id_checks(transaction_targets(
        "no_key_duplicate_row_id_inserts_both_keyed_by_row_id_in_transaction",
    ));
}

fn duplicate_row_id_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for form in Form::ALL {
            check_duplicate_row_id(&target, form, &mut failures);
        }
    }
    report(&failures);
}
