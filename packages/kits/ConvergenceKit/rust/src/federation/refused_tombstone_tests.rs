// codechi:test rit
//! A tombstone the storage refuses is not applied. The
//! storage an engine applies into can refuse a peer's delete: LocusKit's
//! inbound seam refuses an erase of a drawer this device holds as ever
//! accepted (LOCUSKIT_SPEC § S-3). `apply_record` must return the refusal, so
//! the pull loop counts the record as a conflict, and the delete's
//! transaction must commit nothing: no tombstone HLC in `_fed_sync_meta`.
//! The module also gates skew replay at enable (ruling R-7): a held record,
//! tombstone or upsert under every conflict policy, that the storage refuses
//! with `ConstraintViolation` leaves `_fed_pending_skew`; one that fails for
//! any other reason stays queued.

use super::*;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};

mod support;
use support::*;

#[test]
fn a_refused_tombstone_writes_no_hlc_and_is_an_error() {
    for policy in [ConflictPolicy::RemoteWins, ConflictPolicy::LastWriterWinsByHLC, ConflictPolicy::FieldLevelLWW] {
        let raw = storage();
        let refusing: Arc<dyn Storage> = Arc::new(RefusingStorage { inner: raw.clone(), fails: Fails::Deletes, transient: false });
        let table = SyncedTable::new("items", "id").with_direction(SyncDirection::Bidirectional)
            .with_conflict_policy(policy);
        let row_id = Uuid::new_v4();
        apply_record(&upsert(row_id, 500), &table, &raw).expect("seed upsert");
        let tombstone = SyncRecord::new_tombstone("items", row_id,
            HLC { physical_time: 1000, logical_count: 0, node_id: 1 }, 1, "refused-test-kit");
        assert!(apply_record(&tombstone, &table, &refusing).is_err(),
            "{policy:?}: the refusal reaches the pull loop");
        assert_eq!(raw.row_store().count("items", None).unwrap(), 1, "{policy:?}: the row survives");
        let deleted = raw.row_store().count(FED_SYNC_META_TABLE, Some(&StoragePredicate::Eq(
            Column::new(FED_SYNC_META_TABLE.to_string(), "is_deleted".to_string()), TypedValue::Int(1)))).unwrap();
        assert_eq!(deleted, 0, "{policy:?}: no tombstone HLC for a delete that did not apply");
    }
}

/// Skew replay at enable: a held tombstone the storage refuses
/// (`ConstraintViolation`) leaves the queue, since it would be refused on
/// every enable; one that fails for a transient reason stays queued for
/// the next enable (ruling R-7 extends the drop to upserts).
#[test]
fn skew_replay_drops_a_refused_tombstone_and_keeps_a_failed_one() {
    for transient in [false, true] {
        let raw = storage();
        let failing: Arc<dyn Storage> = Arc::new(RefusingStorage { inner: raw.clone(), fails: Fails::Deletes, transient });
        let manifest = SyncManifest::new("refused-test-kit", 1, "zone",
            vec![SyncedTable::new("items", "id").with_direction(SyncDirection::Bidirectional)]);
        let row_id = Uuid::new_v4();
        apply_record(&upsert(row_id, 500), &manifest.tables[0], &raw).expect("seed upsert");
        let tombstone = SyncRecord::new_tombstone("items", row_id,
            HLC { physical_time: 1000, logical_count: 0, node_id: 1 }, 1, "refused-test-kit");
        fed_skew_enqueue(&raw.row_store(), &tombstone, 1_767_225_600_000).expect("enqueue"); // 2026-01-01T00:00:00Z
        fed_skew_replay(&manifest, &failing).expect("replay reads the queue");
        let queued = raw.row_store().count(FED_PENDING_SKEW_TABLE, None).unwrap();
        assert_eq!(queued, usize::from(transient),
            "transient={transient}: a refusal leaves the queue, a transient failure stays");
        assert_eq!(raw.row_store().count("items", None).unwrap(), 1, "transient={transient}: the row survives");
    }
}

/// Skew replay through `enable`: a held insert or update the storage
/// refuses (`ConstraintViolation`) leaves `_fed_pending_skew` under every
/// conflict policy, since every enable would be refused the same way and
/// the held values would otherwise stay on disk until eviction. A held
/// record that fails for any other reason stays queued for the next enable.
/// AppendOnly without tombstones (as here), RemoteWins and LocalWins write
/// outside a transaction;
/// LastWriterWinsByHLC and FieldLevelLWW write inside one.
#[test]
fn enable_replay_drops_a_refused_upsert_and_keeps_a_failed_one() {
    let policies = [ConflictPolicy::AppendOnly, ConflictPolicy::LastWriterWinsByHLC,
        ConflictPolicy::RemoteWins, ConflictPolicy::LocalWins, ConflictPolicy::FieldLevelLWW];
    // Every (policy, transient) outcome is checked before asserting, so a
    // failure names every arm that is wrong, not just the first.
    let mut wrong: Vec<String> = Vec::new();
    for policy in policies {
        for transient in [false, true] {
            let raw = storage();
            let failing: Arc<dyn Storage> =
                Arc::new(RefusingStorage { inner: raw.clone(), fails: Fails::Writes, transient });
            let manifest = SyncManifest::new("refused-test-kit", 1, "zone",
                vec![SyncedTable::new("items", "id").with_direction(SyncDirection::Bidirectional)
                    .with_conflict_policy(policy)]);
            fed_skew_enqueue(&raw.row_store(), &upsert(Uuid::new_v4(), 1000), 1_767_225_600_000).expect("enqueue"); // 2026-01-01T00:00:00Z
            let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()),
                Arc::new(FederationRelay::new()));
            engine.enable(manifest, failing).expect("enable");
            let queued = raw.row_store().count(FED_PENDING_SKEW_TABLE, None).unwrap();
            let written = raw.row_store().count("items", None).unwrap();
            if queued != usize::from(transient) || written != 0 {
                wrong.push(format!("{policy:?} transient={transient}: queued {queued}, written {written}"));
            }
            engine.disable().expect("disable");
        }
    }
    // A refusal leaves the queue, a transient failure stays, and neither writes the row.
    assert!(wrong.is_empty(), "replay outcomes wrong: {wrong:#?}");
}
