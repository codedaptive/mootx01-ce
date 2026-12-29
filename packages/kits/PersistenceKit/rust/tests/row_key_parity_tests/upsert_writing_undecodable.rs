// codechi:test zit
//! A2: an upsert writing an undecodable `row_id` keys from the stored `row_id`.

use persistence_kit::{StorageEvent, TypedValue};

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;
use super::support_keyed::*;

// ---- no_key_upsert_writing_undecodable_row_id_keys_from_stored_row_id (A2) ----

/// An upsert that writes an undecodable `row_id` over a stored decodable one keys its
/// change from the stored row's `row_id`, as it was before the write (ruling A2).
/// The written value is "garbage", which is text that does not decode.
fn check_upsert_writing_undecodable_row_id(
    target: &Target,
    shape: Shape,
    form: Form,
    failures: &mut Vec<String>,
) {
    let label = format!("{} {shape:?} stored row_id {form:?} upserted with row_id garbage", target.label);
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
        &format!("{label}: upsert name = n with row_id garbage"),
        in_path(&*storage, target.path, |rows| {
            rows.upsert(
                &table,
                row(Some(TypedValue::Text("garbage".to_string())), "n", "y"),
                &name_conflict(),
            )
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
fn no_key_upsert_writing_undecodable_row_id_keys_from_stored_row_id() {
    upsert_writing_undecodable_checks(targets(
        "no_key_upsert_writing_undecodable_row_id_keys_from_stored_row_id",
    ));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_upsert_writing_undecodable_row_id_keys_from_stored_row_id_in_transaction() {
    upsert_writing_undecodable_checks(transaction_targets(
        "no_key_upsert_writing_undecodable_row_id_keys_from_stored_row_id_in_transaction",
    ));
}

/// An upsert writing the undecodable text "garbage" over a stored text `row_id`. The
/// change is keyed by the stored `row_id` as it was before the write. Text forms only,
/// because a UUID column cannot store "garbage".
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one.
fn upsert_writing_undecodable_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for shape in shapes_for(&target) {
            for form in [Form::Lower, Form::Upper] {
                check_upsert_writing_undecodable_row_id(&target, shape, form, &mut failures);
            }
        }
    }
    report(&failures);
}
