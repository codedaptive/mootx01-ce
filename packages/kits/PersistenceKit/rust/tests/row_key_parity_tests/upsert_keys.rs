// codechi:test zit
//! An upsert of a keyless row keys from its `row_id`.

use persistence_kit::IndexDeclaration;
use uuid::Uuid;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;

/// V4. An upsert whose values carry `row_id` on a declared `primaryKey: []` table
/// or an undeclared SQL table. The first upsert misses and inserts; the second hits
/// the same `row_id` and updates. Both changes are keyed by `row_id`, with one row left.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one. Each PostgreSQL target creates one database.
///
/// The table has a unique index on `row_id`, because SQL upsert resolves its
/// conflict through a unique index. Only the change key is asserted: the contract
/// fixes the key, and it does not fix the change kind of the miss.
fn check_upsert(target: &Target, shape: Shape, form: Form, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} upsert row_id {form:?}", target.label);
    let (storage, names) = target.storage();
    let indices = vec![IndexDeclaration::new(
        names.of("ux_keyless_row_id"),
        names.of(DECLARED),
        vec!["row_id".to_string()],
    )
    .unique()];
    let Some(table) = open_table(&*storage, &names, shape, Some(form.column()), indices, &label, failures)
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
    let conflict = vec!["row_id".to_string()];

    for value in ["x", "y"] {
        if let Some(handle) = ok(
            failures,
            &format!("{label}: upsert v = {value}"),
            in_path(&*storage, target.path, |rows| {
                rows.upsert(&table, row(Some(form.value()), "a", value), &conflict)
            }),
        ) {
            expect_eq(failures, &format!("{label}: upsert v = {value} RowHandle.key"), handle.key, key);
        }
    }
    let got = changes_after(&rx, 2);
    let keys: Vec<Option<Uuid>> = got.iter().map(|(_, row_key)| *row_key).collect();
    expect_eq(
        failures,
        &format!("{label}: change keys for the miss and the hit"),
        keys,
        vec![Some(key), Some(key)],
    );
    if let Some(count) = ok(
        failures,
        &format!("{label}: count after the miss and the hit"),
        in_path(&*storage, target.path, |rows| rows.count(&table, None)),
    ) {
        expect_eq(failures, &format!("{label}: one row for one row_id"), count, 1);
    }
    close(&*storage, &label, failures);
}

/// no_key_upsert_keys_from_row_id (V4).
///
/// An upsert on a declared `primaryKey: []` table, or an undeclared SQL table,
/// whose values carry `row_id`: the miss and hit both announce `row_id`, with one
/// row afterwards. InMemory runs only the declared shape; it refuses undeclared tables.
// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_upsert_keys_from_row_id() {
    upsert_keys_from_row_id_checks(targets("no_key_upsert_keys_from_row_id"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_upsert_keys_from_row_id_in_transaction() {
    upsert_keys_from_row_id_checks(transaction_targets("no_key_upsert_keys_from_row_id_in_transaction"));
}

fn upsert_keys_from_row_id_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for form in Form::ALL {
            check_upsert(&target, Shape::Declared, form, &mut failures);
            if target.kind != Kind::InMemory {
                check_upsert(&target, Shape::Undeclared, form, &mut failures);
            }
        }
    }
    report(&failures);
}
