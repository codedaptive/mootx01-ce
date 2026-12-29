//! Shared setup for the seam-forward suite: the refusal code and the open helpers.

use persistence_kit::{sqlite_open_v2, StorageError};

/// The rc the single-seam vectors inject. The pinned Display text in
/// `sqlite_open_routing_tests.rs` names the same rc, so the typed error and its
/// text describe one refusal.
pub(super) const REFUSED_RC: i32 = 21;

/// The typed refusal `sqlite_open_v2` returns when the seam reports `rc`.
pub(super) fn expected_refusal(rc: i32) -> Option<StorageError> {
    Some(StorageError::SqliteInitializeFailed { rc })
}

/// The refusal `sqlite_open_v2` returns for `path`, or `None` when the gate let the
/// open through. An open that was let through returns its connection, which this
/// drops. A caller that needs the connection calls `sqlite_open_v2` directly.
pub(super) fn gate_refusal(path: &str) -> Option<StorageError> {
    sqlite_open_v2(path, rusqlite::OpenFlags::default()).err()
}

/// Asserts that `opened` is a working connection: the gate did not refuse, the
/// inner rusqlite open succeeded, and `SELECT 1` answers `1`. Returns the connection.
pub(super) fn assert_opens_and_answers(
    opened: Result<rusqlite::Result<rusqlite::Connection>, StorageError>,
    what: &str,
) -> rusqlite::Connection {
    let conn = match opened {
        Ok(Ok(conn)) => conn,
        Ok(Err(e)) => panic!("{what}: the inner rusqlite open must succeed: {e}"),
        Err(e) => panic!("{what}: the gate must not refuse: {e}"),
    };
    let one: i64 = conn
        .query_row("SELECT 1", [], |row| row.get(0))
        .unwrap_or_else(|e| panic!("{what}: SELECT 1 must answer: {e}"));
    assert_eq!(one, 1, "{what}: SELECT 1 must return 1");
    conn
}
