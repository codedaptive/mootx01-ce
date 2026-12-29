// codechi:test zit
//! K-557: an update or delete over an undecodable `row_id` records no change.

use persistence_kit::{ColumnDeclaration, StorageEvent, TypedValue};

use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_keyed::*;

// ---- no_key_undecodable_row_id_update_and_delete_record_no_change (K-557) ----

/// A `row_id` that is text but not a UUID, on a table with no declared key. The
/// insert succeeds with a minted, non-nil key. The update and delete count the row
/// and record no change (S-45, K-557).
fn check_undecodable_row_id_writes_record_nothing(
    target: &Target,
    shape: Shape,
    failures: &mut Vec<String>,
) {
    let label = format!("{} {shape:?} row_id not-a-uuid", target.label);
    let (storage, names) = target.storage();
    let Some(table) = open_table(
        &*storage,
        &names,
        shape,
        Some(ColumnDeclaration::text("row_id")),
        Vec::new(),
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

    let minted = ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| {
            rows.insert(
                &table,
                row(Some(TypedValue::Text("not-a-uuid".to_string())), "a", "x"),
            )
        }),
    )
    .map(|handle| handle.key);
    let inserted = changes_after(&rx, 1);
    if let Some(key) = minted {
        if key.is_nil() {
            failures.push(format!("{label}: insert minted the nil key"));
        }
        expect_changes(
            failures,
            &format!("{label}: the insert change"),
            &inserted,
            &[(StorageEvent::Insert, Some(key))],
        );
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
        in_path(&*storage, target.path, |rows| rows.delete(&table, &name_is(&table, "a"))),
    ) {
        expect_eq(failures, &format!("{label}: delete count"), count, 1);
    }

    let later = changes_after(&rx, 0);
    expect_changes(failures, &format!("{label}: the update and delete changes"), &later, &[]);
    close(&*storage, &label, failures);
}

#[test]
fn no_key_undecodable_row_id_update_and_delete_record_no_change() {
    undecodable_row_id_update_and_delete_checks(targets(
        "no_key_undecodable_row_id_update_and_delete_record_no_change",
    ));
}

#[test]
fn no_key_undecodable_row_id_update_and_delete_record_no_change_in_transaction() {
    undecodable_row_id_update_and_delete_checks(transaction_targets(
        "no_key_undecodable_row_id_update_and_delete_record_no_change_in_transaction",
    ));
}

/// A `row_id` that does not decode, on a declared `primaryKey: []` table and on an
/// undeclared SQL table. Update and delete count the row and record no change.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one.
fn undecodable_row_id_update_and_delete_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for shape in shapes_for(&target) {
            check_undecodable_row_id_writes_record_nothing(&target, shape, &mut failures);
        }
    }
    report(&failures);
}
