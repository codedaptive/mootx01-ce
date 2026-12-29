// codechi:test zit
//! Insert, update and delete of a keyless row share one key, its `row_id`.

use persistence_kit::StorageEvent;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_inmemory_refusal::*;

/// V1 and V2. One row whose `row_id` decodes is written, updated and deleted. Insert,
/// update and delete each announce `row_id` as the row key, and the insert's
/// `RowHandle.key` is that same key.
fn check_insert_update_delete(target: &Target, shape: Shape, form: Form, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} row_id {form:?}", target.label);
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
    let key = row_uuid();

    if let Some(handle) = ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| {
            rows.insert(&table, row(Some(form.value()), "a", "x"))
        }),
    ) {
        expect_eq(failures, &format!("{label}: insert RowHandle.key"), handle.key, key);
    }
    if let Some(count) = ok(
        failures,
        &format!("{label}: update where name = a"),
        in_path(&*storage, target.path, |rows| {
            rows.update(&table, set_v("z"), &name_is(&table, "a"))
        }),
    ) {
        expect_eq(failures, &format!("{label}: update count"), count, 1);
    }
    if let Some(count) = ok(
        failures,
        &format!("{label}: delete where name = a"),
        in_path(&*storage, target.path, |rows| {
            rows.delete(&table, &name_is(&table, "a"))
        }),
    ) {
        expect_eq(failures, &format!("{label}: delete count"), count, 1);
    }

    let got = changes_after(&rx, 3);
    expect_changes(
        failures,
        &format!("{label}: changes"),
        &got,
        &[
            (StorageEvent::Insert, Some(key)),
            (StorageEvent::Update, Some(key)),
            (StorageEvent::Delete, Some(key)),
        ],
    );
    close(&*storage, &label, failures);
}

/// no_key_row_id_insert_update_delete_share_one_key (V1, V2).
///
/// On SQLite and PostgreSQL an undeclared table with a `row_id` column, and a table
/// declared with `primaryKey: []` and a `row_id` column, each announce `row_id` for
/// insert, update and delete. On InMemory the undeclared table is refused, and the
/// declared table is keyed by `row_id`.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one. Each PostgreSQL target creates one database.
// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_row_id_insert_update_delete_share_one_key() {
    share_one_key_checks(targets("no_key_row_id_insert_update_delete_share_one_key"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_row_id_insert_update_delete_share_one_key_in_transaction() {
    share_one_key_checks(transaction_targets(
        "no_key_row_id_insert_update_delete_share_one_key_in_transaction",
    ));
}

fn share_one_key_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for form in Form::ALL {
            if target.kind == Kind::InMemory {
                check_inmemory_undeclared_refused(&target, Some(form), &mut failures);
            } else {
                check_insert_update_delete(&target, Shape::Undeclared, form, &mut failures);
            }
            check_insert_update_delete(&target, Shape::Declared, form, &mut failures);
        }
    }
    report(&failures);
}
