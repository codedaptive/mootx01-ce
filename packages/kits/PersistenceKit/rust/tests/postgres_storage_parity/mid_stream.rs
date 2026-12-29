// codechi:test zit
//! A live scan failing mid-stream raises the typed error, pooled and in a block.

use persistence_kit::error::StorageError;
use persistence_kit::Storage;
use super::support::*;

/// SPEC B-2c, live: a scan the server fails while its rows stream raises the
/// typed error on the pooled store, as a write would. The postgres crate's
/// `query` reads every row before it returns, so the error arrives through
/// the same `statement_failed` mapping.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn live_scan_failing_mid_stream_pooled_raises_the_typed_error() {
    let Some(url) = url() else { return };
    let storage = open_midstream(&url);
    let rs = storage.row_store();
    let scanned = rs.query("midstream_scan", None, &[], None, None);
    eprintln!("live_scan_failing_mid_stream_pooled: query {scanned:?}");
    assert!(is_midstream_append_only(&scanned), "query: {scanned:?}");
    let counted = rs.count("midstream_scan", None);
    eprintln!("live_scan_failing_mid_stream_pooled: count {counted:?}");
    assert!(is_midstream_append_only(&counted), "count: {counted:?}");
    assert_eq!(rs.count("midstream_items", None).expect("count after"), 3);
}

/// SPEC B-2c, live: in a block the scan raises the typed error and marks the
/// transaction, so the next operation and the block raise `TransactionEnded`.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn live_scan_failing_mid_stream_in_a_block_ends_the_block() {
    let Some(url) = url() else { return };
    use persistence_kit::IsolationLevel;
    let storage = open_midstream(&url);
    let result = storage.transaction(IsolationLevel::ReadCommitted, &mut |txn| {
        let scanned = txn.row_store().query("midstream_scan", None, &[], None, None);
        eprintln!("live_scan_failing_mid_stream_in_a_block: query {scanned:?}");
        assert!(is_midstream_append_only(&scanned), "query: {scanned:?}");
        let after = txn.row_store().count("midstream_items", None);
        eprintln!("live_scan_failing_mid_stream_in_a_block: next operation {after:?}");
        assert!(matches!(after, Err(StorageError::TransactionEnded { .. })), "next operation: {after:?}");
        Ok(())
    });
    assert!(matches!(result, Err(StorageError::TransactionEnded { .. })), "the block ends: {result:?}");
    assert_eq!(storage.row_store().count("midstream_items", None).expect("count after"), 3);
}
