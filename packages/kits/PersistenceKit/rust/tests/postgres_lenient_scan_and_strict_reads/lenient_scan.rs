// codechi:test zit
//! The lenient scan skips only the unreadable row; blob reads raise instead of panicking.

use persistence_kit::{IsolationLevel, Storage};
use super::support::*;

#[test]
fn postgres_lenient_scan_skips_only_the_unreadable_row() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    plant_three_rows_one_unreadable(&mut client, &ns);
    let rows = storage.row_store();
    assert_two_readable_one_skipped(
        rows.query_skip_corrupt("scan_items", None, &[], None, None).expect("lenient scan"),
        "postgres_lenient_scan_skips_only_the_unreadable_row",
    );
    assert!(rows.query("scan_items", None, &[], None, None).is_err(), "the strict read still raises");
    assert_two_readable_one_skipped(
        rows.query_projected_skip_corrupt("scan_items", &["label", "fp"], None, &[], None, None)
            .expect("projected lenient scan"),
        "postgres_projected_lenient_scan_skips_only_the_unreadable_row",
    );
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_lenient_scan_skips_inside_a_transaction_block() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    plant_three_rows_one_unreadable(&mut client, &ns);
    let mut result = None;
    let mut projected = None;
    storage
        .transaction(IsolationLevel::ReadCommitted, &mut |txn| {
            result = Some(txn.row_store().query_skip_corrupt("scan_items", None, &[], None, None)?);
            projected = Some(txn.row_store().query_projected_skip_corrupt(
                "scan_items", &["label", "fp"], None, &[], None, None,
            )?);
            Ok(())
        })
        .expect("block");
    assert_two_readable_one_skipped(result.expect("ran"), "postgres_lenient_scan_skips_inside_a_transaction_block");
    assert_two_readable_one_skipped(
        projected.expect("ran"),
        "postgres_projected_lenient_scan_skips_inside_a_transaction_block",
    );
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_lenient_scan_skips_through_the_cache() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, true);
    plant_three_rows_one_unreadable(&mut client, &ns);
    assert_two_readable_one_skipped(
        storage.row_store().query_skip_corrupt("scan_items", None, &[], None, None).expect("lenient scan"),
        "postgres_lenient_scan_skips_through_the_cache",
    );
}

// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_blob_reads_raise_instead_of_panicking() {
    let Some(url) = url() else { return };
    let (storage, ns, mut client) = open(&url, false);
    storage.blob_store().put("k", b"bytes").expect("put");
    // The bytes column read as TEXT does not decode as BYTEA.
    client
        .batch_execute(&format!(
            "ALTER TABLE \"{ns}\"._storagekit_blobs ALTER COLUMN bytes TYPE text USING encode(bytes, 'escape')"
        ))
        .expect("retype bytes");
    assert_corrupt(storage.blob_store().get("k"), "_storagekit_blobs", "bytes", "blob get (pool)");
    let mut tx_result = None;
    let _ = storage.transaction(IsolationLevel::ReadCommitted, &mut |txn| {
        tx_result = Some(txn.blob_store().get("k"));
        Ok(())
    });
    assert_corrupt(tx_result.expect("ran"), "_storagekit_blobs", "bytes", "blob get (transaction)");
    // The key column read as BYTEA does not decode as TEXT.
    client
        .batch_execute(&format!(
            "ALTER TABLE \"{ns}\"._storagekit_blobs ALTER COLUMN key TYPE bytea USING convert_to(key, 'UTF8')"
        ))
        .expect("retype key");
    assert_corrupt(storage.blob_store().list_keys(), "_storagekit_blobs", "key", "blob keys (pool)");
    let mut tx_keys = None;
    let _ = storage.transaction(IsolationLevel::ReadCommitted, &mut |txn| {
        tx_keys = Some(txn.blob_store().list_keys());
        Ok(())
    });
    assert_corrupt(tx_keys.expect("ran"), "_storagekit_blobs", "key", "blob keys (transaction)");
}
