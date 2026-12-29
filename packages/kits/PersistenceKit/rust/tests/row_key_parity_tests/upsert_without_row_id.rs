// codechi:test zit
//! K-589: an upsert without a `row_id` keys from the stored `row_id`.

use persistence_kit::StorageEvent;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_keyed::*;

// ---- no_key_upsert_without_row_id_keys_from_stored_row_id (K-589) ----

/// An upsert whose values carry no `row_id`, on a table whose stored row holds a
/// decodable `row_id` (K-589). The upsert hits the stored row, so its change and its
/// handle are keyed by that stored `row_id`.
fn check_upsert_without_row_id(target: &Target, shape: Shape, form: Form, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} stored row_id {form:?} upserted without row_id", target.label);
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

    if let Some(handle) = ok(
        failures,
        &format!("{label}: upsert name = n"),
        in_path(&*storage, target.path, |rows| {
            rows.upsert(&table, row(None, "n", "y"), &name_conflict())
        }),
    ) {
        expect_eq(failures, &format!("{label}: upsert RowHandle.key"), handle.key, key);
    }
    let upserted = changes_after(&rx, 1);
    expect_changes(
        failures,
        &format!("{label}: the upsert change"),
        &upserted,
        &[(StorageEvent::Update, Some(key))],
    );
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
fn no_key_upsert_without_row_id_keys_from_stored_row_id() {
    upsert_without_row_id_checks(targets("no_key_upsert_without_row_id_keys_from_stored_row_id"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_upsert_without_row_id_keys_from_stored_row_id_in_transaction() {
    upsert_without_row_id_checks(transaction_targets(
        "no_key_upsert_without_row_id_keys_from_stored_row_id_in_transaction",
    ));
}

/// An upsert on the conflict column `name`, writing no `row_id`, over a stored row
/// whose `row_id` decodes. The change and the handle carry the stored `row_id`.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one.
fn upsert_without_row_id_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for shape in shapes_for(&target) {
            for form in Form::ALL {
                check_upsert_without_row_id(&target, shape, form, &mut failures);
            }
        }
    }
    report(&failures);
}
