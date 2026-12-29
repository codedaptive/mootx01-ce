// codechi:test zit
//! A refused or failed read during an apply drives no decision, at pull or at replay.

use super::support::*;
use super::*;

/// A pulled record whose table the manifest does not declare is refused
/// before any row operation names it.
#[test]
fn inbound_record_for_undeclared_table_touches_no_storage() {
    let relay = Arc::new(FederationRelay::new());
    let mut a = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut b = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    a.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), raw_storage(false)).expect("enable a");
    let (storage_b, probe) = probed(&raw_storage(false), Probe::default());
    b.enable(manifest(ConflictPolicy::LastWriterWinsByHLC), storage_b).expect("enable b");
    let family = crate::pairing::HyperplaneFamilySpec::new(42);
    a.pair(&b, family.clone()).expect("pair a");
    b.pair(&a, family).expect("pair b");
    a.enqueue(upsert("ghost", Uuid::new_v4(), "from the peer", 1)).expect("enqueue");
    a.push().expect("push");
    let receipt = b.pull().expect("pull");
    assert_eq!((receipt.conflicts, receipt.pulled), (1, 0), "the record is refused, not applied");
    assert_eq!(probe.touched("ghost"), Vec::<Op>::new(), "no row operation names the undeclared table");
}

/// Under LocalWins the insert runs only when `count` finds no row. A
/// refused `count` is not "no row", whether the storage answers
/// `InvalidQuery` or `ConstraintViolation`: at enable the held record's
/// replay fails and stays queued, at pull the record is one conflict, and
/// no insert runs in either.
#[test]
fn local_wins_count_refusal_is_not_swallowed() {
    for constraint in [false, true] {
        let mut p = paired(ConflictPolicy::LocalWins);
        let (storage, probe) = probed(&p.raw, Probe { refuse: vec![("items", Op::Count)], constraint, ..Probe::default() });
        let held_id = Uuid::new_v4();
        p.hold_then_replay(upsert_at("items", held_id, "held", 1000, 2), ConflictPolicy::LocalWins, storage);
        assert!(probe.touched("items").contains(&Op::Count), "constraint={constraint}: the replay reached the refused count");
        assert_eq!(held(&p.raw), 1, "constraint={constraint}: the held record stays queued after a refused count");
        assert!(!probe.touched("items").contains(&Op::InsertSync), "constraint={constraint}: no insert at replay");
        assert_eq!(note_of(&p.raw, held_id), None, "constraint={constraint}: replay wrote no row");

        let pulled_id = Uuid::new_v4();
        let receipt = p.deliver(upsert_at("items", pulled_id, "pulled", 2000, 2));
        assert_eq!((receipt.conflicts, receipt.pulled), (1, 0), "constraint={constraint}: one conflict, nothing applied");
        assert!(!probe.touched("items").contains(&Op::InsertSync), "constraint={constraint}: no insert at pull");
        assert_eq!(note_of(&p.raw, pulled_id), None, "constraint={constraint}: pull wrote no row");
    }
}

/// Under FieldLevelLWW a tombstone older than the row's column HLCs loses
/// (edit beats delete). When `_fed_sync_meta_cols` cannot be read, under
/// either refusal, the engine cannot know that, so it deletes nothing: the
/// held tombstone stays queued at enable, and a pulled one is one conflict.
#[test]
fn field_level_lww_tombstone_with_unreadable_column_hlcs_deletes_nothing() {
    for constraint in [false, true] {
        let mut p = paired(ConflictPolicy::FieldLevelLWW);
        let row_id = Uuid::new_v4();
        assert_eq!(p.deliver(upsert("items", row_id, "edited", 2000)).pulled, 1, "constraint={constraint}: the edit is applied");
        let (storage, probe) = probed(&p.raw,
            Probe { refuse: vec![(FED_SYNC_META_COLS_TABLE, Op::Query)], constraint, ..Probe::default() });
        p.hold_then_replay(tombstone_at(row_id, 1000, 2), ConflictPolicy::FieldLevelLWW, storage);
        assert_eq!(held(&p.raw), 1, "constraint={constraint}: the held tombstone stays queued");
        assert_eq!(note_of(&p.raw, row_id).as_deref(), Some("edited"), "constraint={constraint}: the row survives replay");
        assert!(!probe.touched("items").contains(&Op::DeleteSync), "constraint={constraint}: no delete at replay");

        let receipt = p.deliver(tombstone_at(row_id, 1500, 2));
        assert_eq!((receipt.conflicts, receipt.pulled), (1, 0), "constraint={constraint}: one conflict, nothing applied");
        assert_eq!(note_of(&p.raw, row_id).as_deref(), Some("edited"), "constraint={constraint}: the row survives pull");
        assert!(!probe.touched("items").contains(&Op::DeleteSync), "constraint={constraint}: no delete at pull");
    }
}

/// Under LastWriterWinsByHLC an upsert older than the stored sync HLC
/// loses. When `_fed_sync_meta` cannot be read, under either refusal, the
/// engine writes nothing: the held upsert stays queued at enable, and a
/// pulled one is one conflict.
#[test]
fn lww_apply_with_unreadable_sync_hlc_writes_nothing() {
    for constraint in [false, true] {
        let mut p = paired(ConflictPolicy::LastWriterWinsByHLC);
        let row_id = Uuid::new_v4();
        assert_eq!(p.deliver(upsert("items", row_id, "fresh", 2000)).pulled, 1, "constraint={constraint}: the value is applied");
        let (storage, probe) = probed(&p.raw,
            Probe { refuse: vec![(FED_SYNC_META_TABLE, Op::Query)], constraint, ..Probe::default() });
        p.hold_then_replay(upsert_at("items", row_id, "stale", 1000, 2), ConflictPolicy::LastWriterWinsByHLC, storage);
        assert_eq!(held(&p.raw), 1, "constraint={constraint}: the held upsert stays queued");
        assert_eq!(note_of(&p.raw, row_id).as_deref(), Some("fresh"), "constraint={constraint}: replay leaves the value");
        assert!(!probe.touched("items").contains(&Op::UpsertSync), "constraint={constraint}: no write at replay");

        let receipt = p.deliver(upsert_at("items", row_id, "stale", 1500, 2));
        assert_eq!((receipt.conflicts, receipt.pulled), (1, 0), "constraint={constraint}: one conflict, nothing applied");
        assert_eq!(note_of(&p.raw, row_id).as_deref(), Some("fresh"), "constraint={constraint}: pull leaves the value");
        assert!(!probe.touched("items").contains(&Op::UpsertSync), "constraint={constraint}: no write at pull");
    }
}
