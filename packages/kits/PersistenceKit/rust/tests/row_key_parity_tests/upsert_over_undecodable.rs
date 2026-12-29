// codechi:test zit
//! B-11 R1: an upsert over an undecodable stored `row_id` records no change.

use persistence_kit::{ColumnDeclaration, StorageEvent, TypedValue};

use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_keyed::*;

// ---- no_key_upsert_over_undecodable_stored_row_id_records_no_change (B-11 R1) ----

/// An upsert that updates a stored row whose `row_id` does not decode records no
/// change (B-11 R1, S-76). Its handle carries a freshly minted key, which differs
/// from the key the insert minted, because no stored row holds the handle's key.
fn check_upsert_over_undecodable_row_id(target: &Target, shape: Shape, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} stored row_id not-a-uuid upserted without row_id", target.label);
    let (storage, names) = target.storage();
    let Some(table) = open_table(
        &*storage,
        &names,
        shape,
        Some(ColumnDeclaration::text("row_id").nullable()),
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

    let minted = ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| {
            rows.insert(
                &table,
                row(Some(TypedValue::Text("not-a-uuid".to_string())), "n", "x"),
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

    let upserted = ok(
        failures,
        &format!("{label}: upsert name = n"),
        in_path(&*storage, target.path, |rows| {
            rows.upsert(&table, row(None, "n", "y"), &name_conflict())
        }),
    )
    .map(|handle| handle.key);
    if let (Some(first), Some(second)) = (minted, upserted) {
        if second.is_nil() {
            failures.push(format!("{label}: upsert minted the nil key"));
        }
        if second == first {
            failures.push(format!(
                "{label}: upsert handle carries the insert's key {first}, but B-11 R1 requires a freshly minted key"
            ));
        }
    }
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

#[test]
fn no_key_upsert_over_undecodable_stored_row_id_records_no_change() {
    upsert_over_undecodable_checks(targets(
        "no_key_upsert_over_undecodable_stored_row_id_records_no_change",
    ));
}

#[test]
fn no_key_upsert_over_undecodable_stored_row_id_records_no_change_in_transaction() {
    upsert_over_undecodable_checks(transaction_targets(
        "no_key_upsert_over_undecodable_stored_row_id_records_no_change_in_transaction",
    ));
}

/// An upsert over a stored row whose `row_id` is "not-a-uuid": no change, and a
/// handle key other than the insert's.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one.
fn upsert_over_undecodable_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for shape in shapes_for(&target) {
            check_upsert_over_undecodable_row_id(&target, shape, &mut failures);
        }
    }
    report(&failures);
}
