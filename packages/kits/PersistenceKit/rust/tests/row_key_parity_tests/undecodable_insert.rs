// codechi:test zit
//! An insert whose `row_id` does not decode mints a key.

use persistence_kit::StorageEvent;

use super::support::*;
use super::support_targets::*;
use super::support_report::*;
use super::support_table::*;

/// V5. A `row_id` that does not decode. The insert succeeds and carries a non-nil
/// minted key, which the insert change and `RowHandle.key` both report.
///
/// Update and delete then count the row and record no change, on every backend
/// (S-45, K-557): the row has no key a change could carry.
fn check_undecodable_row_id(target: &Target, shape: Shape, junk: Junk, failures: &mut Vec<String>) {
    let label = format!("{} {shape:?} row_id {junk:?}", target.label);
    let (storage, names) = target.storage();
    let Some(table) = open_table(&*storage, &names, shape, Some(junk.column()), Vec::new(), &label, failures)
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

    let minted = ok(
        failures,
        &format!("{label}: insert"),
        in_path(&*storage, target.path, |rows| {
            rows.insert(&table, row(Some(junk.value()), "a", "x"))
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

    // Every backend: no update or delete change, and the rows were counted above.
    let later = changes_after(&rx, 0);
    expect_changes(failures, &format!("{label}: the update and delete changes"), &later, &[]);
    close(&*storage, &label, failures);
}

/// no_key_undecodable_row_id_insert_mints_key (V5).
///
/// A `row_id` that does not decode (an integer, empty text, text that is not a UUID,
/// or null) still lets the insert succeed with a minted, non-nil key. Update and
/// delete count the row and record no change on every backend.
///
/// A missing change waits for the CHANGE_WAIT watchdog before the check reports it, so a
/// red run takes longer than a green one. Each PostgreSQL target creates one database.
// slow: runs SQLite, InMemory and live PostgreSQL targets; the PostgreSQL target creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_undecodable_row_id_insert_mints_key() {
    undecodable_row_id_insert_checks(targets("no_key_undecodable_row_id_insert_mints_key"));
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn no_key_undecodable_row_id_insert_mints_key_in_transaction() {
    undecodable_row_id_insert_checks(transaction_targets(
        "no_key_undecodable_row_id_insert_mints_key_in_transaction",
    ));
}

fn undecodable_row_id_insert_checks(targets: Vec<Target>) {
    let mut failures = Vec::new();
    for target in targets {
        for junk in Junk::ALL {
            if target.kind != Kind::InMemory {
                check_undecodable_row_id(&target, Shape::Undeclared, junk, &mut failures);
            }
            check_undecodable_row_id(&target, Shape::Declared, junk, &mut failures);
        }
    }
    report(&failures);
}
