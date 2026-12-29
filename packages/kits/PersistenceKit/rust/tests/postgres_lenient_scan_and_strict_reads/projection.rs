// codechi:test zit
//! Projected reads ignore an unselected unreadable cell; an empty projection is a full read.

use persistence_kit::{IsolationLevel, Storage};
use super::support::*;

/// S-170, pool: a projection of `label` never decodes the unreadable `fp`
/// cell of the middle row, so the strict read returns all three rows and the
/// lenient read counts none skipped. Selecting `fp` still raises on the strict
/// read; the lenient read of the selected cell is the control in
/// `postgres_lenient_scan_skips_only_the_unreadable_row`.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_projected_reads_ignore_an_unselected_unreadable_cell() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    plant_three_rows_one_unreadable(&mut client, &ns);
    let rows = storage.row_store();
    let strict = rows
        .query_projected("scan_items", &["label"], None, &[], None, None)
        .expect("strict projected read of [label]");
    assert_labels_and_keys(&strict, &["r1", "r2", "r3"], &["label"], "postgres strict projected [label]");
    let (lenient, skipped) = rows
        .query_projected_skip_corrupt("scan_items", &["label"], None, &[], None, None)
        .expect("lenient projected scan of [label]");
    assert_eq!(skipped, 0, "postgres lenient projected [label]: nothing is skipped");
    assert_labels_and_keys(&lenient, &["r1", "r2", "r3"], &["label"], "postgres lenient projected [label]");
    assert_corrupt(
        rows.query_projected("scan_items", &["label", "fp"], None, &[], None, None),
        "scan_items",
        "fp",
        "postgres strict projected [label, fp]",
    );
}

/// S-170, transaction block: the same two reads through the transaction's own
/// row store return the same rows as the pool does.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_projected_reads_ignore_an_unselected_unreadable_cell_inside_a_transaction_block() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    plant_three_rows_one_unreadable(&mut client, &ns);
    let mut strict = None;
    let mut lenient = None;
    storage
        .transaction(IsolationLevel::ReadCommitted, &mut |txn| {
            strict = Some(txn.row_store().query_projected("scan_items", &["label"], None, &[], None, None)?);
            lenient = Some(txn.row_store().query_projected_skip_corrupt(
                "scan_items", &["label"], None, &[], None, None,
            )?);
            Ok(())
        })
        .expect("block");
    assert_labels_and_keys(
        &strict.expect("ran"),
        &["r1", "r2", "r3"],
        &["label"],
        "postgres transaction strict projected [label]",
    );
    let (rows, skipped) = lenient.expect("ran");
    assert_eq!(skipped, 0, "postgres transaction lenient projected [label]: nothing is skipped");
    assert_labels_and_keys(&rows, &["r1", "r2", "r3"], &["label"], "postgres transaction lenient projected [label]");
}

/// S-171: an empty projection list is a full read, strict and lenient, as
/// `None` is. A full row includes the middle row's unreadable `fp`, so the
/// strict read raises, as a full read does; the lenient read skips that one
/// row and returns the other two with both columns. Once the unreadable row is
/// gone, the strict read returns the two readable rows in full.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_empty_projection_is_a_full_read_strict_and_lenient() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    plant_three_rows_one_unreadable(&mut client, &ns);
    let rows = storage.row_store();
    assert!(
        rows.query_projected("scan_items", &[], None, &[], None, None).is_err(),
        "an empty projection reads the full row, so the unreadable fp raises"
    );
    let (clean, skipped) = rows
        .query_projected_skip_corrupt("scan_items", &[], None, &[], None, None)
        .expect("lenient full read through an empty projection");
    assert_eq!(skipped, 1, "postgres lenient empty projection: the unreadable row is counted");
    assert_labels_and_keys(&clean, &["r1", "r3"], &["fp", "label"], "postgres lenient empty projection");
    client
        .batch_execute(&format!("DELETE FROM \"{ns}\".scan_items WHERE label = 'r2'"))
        .expect("remove the unreadable row");
    let strict = rows
        .query_projected("scan_items", &[], None, &[], None, None)
        .expect("strict empty projection once the unreadable row is gone");
    assert_labels_and_keys(&strict, &["r1", "r3"], &["fp", "label"], "postgres strict empty projection");
}
