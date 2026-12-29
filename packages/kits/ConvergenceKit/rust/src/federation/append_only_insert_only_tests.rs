// codechi:test zit
//! AppendOnly is insert-if-absent (SPEC B-4, PLAYGROUND Rule 2; rulings S-217,
//! S-218). A pulled record for a row this device already holds is a silent
//! no-op, identical or differing: it counts as pulled, never as a conflict, and
//! the held row keeps its values. An absent row is inserted. A table that
//! allows tombstones keeps its HLC gate (a record at or below the stored HLC is
//! skipped, so a stale insert never resurrects a deleted row) and applies a
//! remote delete through the LWW tombstone arm; a table that does not ignores
//! remote deletes. Skew replay at enable follows the same rule.
//!
//! Every gate drives the public engine (`enable`, `pair`, `enqueue`, `push`,
//! `pull`) and seeds held rows through a pull, never a local write. Swift
//! twins carry the same names in lowerCamelCase.

use super::*;

mod support;
use support::*;

/// A differing record for a held row is not applied: the row keeps its
/// first values, and the record counts as pulled, not as a conflict.
#[test]
fn append_only_held_row_differing_record_is_not_applied() {
    let mut p = paired(false);
    let k = Uuid::new_v4();
    p.seed(k, "first", 1000);
    let receipt = p.deliver(record(k, "second", 2000));
    assert_eq!(body_of(&p.raw, k).as_deref(), Some("first"), "the held row keeps its first body");
    assert_eq!(rows(&p.raw), 1, "one row");
    assert_eq!((receipt.pulled, receipt.conflicts), (1, 0), "the no-op counts as pulled, not as a conflict");
}

/// The same record delivered twice leaves the row as it was.
#[test]
fn append_only_identical_redelivery_is_noop() {
    let mut p = paired(false);
    let k = Uuid::new_v4();
    p.seed(k, "first", 1000);
    let receipt = p.deliver(record(k, "first", 1000));
    assert_eq!(body_of(&p.raw, k).as_deref(), Some("first"), "the row is unchanged");
    assert_eq!(rows(&p.raw), 1, "one row");
    assert_eq!((receipt.pulled, receipt.conflicts), (1, 0), "the redelivery counts as pulled, not as a conflict");
}

/// A record for a row this device does not hold is inserted.
#[test]
fn append_only_absent_row_is_inserted() {
    let mut p = paired(false);
    let k = Uuid::new_v4();
    let receipt = p.deliver(record(k, "first", 1000));
    assert_eq!((receipt.pulled, receipt.conflicts), (1, 0), "the record is applied");
    assert_eq!(body_of(&p.raw, k).as_deref(), Some("first"), "the row is inserted");
    assert_eq!(rows(&p.raw), 1, "one row");
}

/// A table that allows tombstones applies a newer remote delete.
#[test]
fn append_only_tombstone_table_remote_delete_deletes() {
    let mut p = paired(true);
    let k = Uuid::new_v4();
    p.seed(k, "first", 1000);
    let receipt = p.deliver(tombstone(k, 2000));
    assert_eq!(receipt.conflicts, 0, "the delete is not a conflict");
    assert_eq!(body_of(&p.raw, k), None, "the row is gone");
    assert_eq!(rows(&p.raw), 0, "no row");
}

/// A table that does not allow tombstones ignores a remote delete.
#[test]
fn append_only_non_tombstone_table_ignores_remote_delete() {
    let mut p = paired(false);
    let k = Uuid::new_v4();
    p.seed(k, "first", 1000);
    p.deliver(tombstone(k, 2000));
    assert_eq!(body_of(&p.raw, k).as_deref(), Some("first"), "the row remains");
    assert_eq!(rows(&p.raw), 1, "one row");
}

/// On a table that allows tombstones, a differing record for a held row is
/// not applied either.
#[test]
fn append_only_tombstone_table_held_row_differing_record_is_not_applied() {
    let mut p = paired(true);
    let k = Uuid::new_v4();
    p.seed(k, "first", 1000);
    let receipt = p.deliver(record(k, "second", 2000));
    assert_eq!(body_of(&p.raw, k).as_deref(), Some("first"), "the held row keeps its first body");
    assert_eq!(rows(&p.raw), 1, "one row");
    assert_eq!((receipt.pulled, receipt.conflicts), (1, 0), "the no-op counts as pulled, not as a conflict");
}

/// After a remote delete at h2, an insert at exactly h2 does not resurrect
/// the row: the HLC gate skips a record at or below the tombstone's HLC.
#[test]
fn append_only_tombstone_table_stale_insert_does_not_resurrect() {
    let mut p = paired(true);
    let k = Uuid::new_v4();
    p.seed(k, "first", 1000);
    p.deliver(tombstone(k, 2000));
    assert_eq!(body_of(&p.raw, k), None, "the tombstone deleted the row");
    let receipt = p.deliver(record(k, "again", 2000));
    assert_eq!(receipt.conflicts, 0, "the skipped insert is not a conflict");
    assert_eq!(body_of(&p.raw, k), None, "the row stays absent");
    assert_eq!(rows(&p.raw), 0, "no row");
}

/// A newer-schema record for a held row, replayed from `_fed_pending_skew`
/// once the manifest's schema advances, is a no-op that leaves the queue.
#[test]
fn append_only_skew_replay_of_held_row_is_noop() {
    let mut p = paired(false);
    let k = Uuid::new_v4();
    p.seed(k, "first", 1000);
    fed_skew_enqueue(&p.raw.row_store(), &record_at(k, "second", 2000, 2), 1_767_225_600_000) // 2026-01-01T00:00:00Z
        .expect("enqueue the newer-schema record");
    assert_eq!(p.raw.row_store().count(FED_PENDING_SKEW_TABLE, None).unwrap(), 1, "the record is held");
    p.receiver.disable().expect("disable receiver");
    p.receiver.enable(manifest_at(p.tombstones, 2), p.raw.clone()).expect("re-enable at schema 2 replays the queue");
    assert_eq!(body_of(&p.raw, k).as_deref(), Some("first"), "the replay leaves the held row unchanged");
    assert_eq!(rows(&p.raw), 1, "one row");
    assert_eq!(p.raw.row_store().count(FED_PENDING_SKEW_TABLE, None).unwrap(), 0, "the skew queue is empty");
}
