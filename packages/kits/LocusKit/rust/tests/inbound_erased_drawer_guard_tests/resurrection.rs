// codechi:test rit
//! An expunged or peer-erased drawer is not resurrected by a later write.

use std::collections::BTreeMap;

use locus_kit::adjectives::AdjectiveSensitivity;
use persistence_kit::*;

use super::support::{NOW, ID, CONTENT, Backend, Estate, estate, file, spellings, drawer_rows, ledger, sent_row, tombstoned, Path, send, assert_every_path_refused, erase_marker, ledger_ids};

/// Erase the drawer through the real expunge, naming it as `spelling`.
fn expunge(e: &Estate, spelling: &str) {
    let outcome = e.store
        .expunge_gated(spelling, "owner", Some("erase"), NOW + 500, true, AdjectiveSensitivity::Secret, false)
        .unwrap();
    assert!(!outcome.scrubbed_ids.is_empty(), "the expunge scrubbed the drawer");
}

// The resurrection cases

/// Cases 1 and 3: the expunge was never stamped outbound, or it is an update
/// no sync tombstone protects, so the peer's pre-erase copy (same or older
/// HLC) arrives as it was stored. Refused on every path, on both backends; the
/// scrubbed row keeps empty content and its `tombstonedAt`.
#[test]
fn the_pre_erase_copy_of_an_expunged_drawer_is_refused() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        let e = estate(backend);
        file(&e, ID);
        let peer_copy = sent_row(e.raw.as_ref(), ID);
        expunge(&e, ID);
        let scrubbed = sent_row(e.raw.as_ref(), ID);
        assert!(tombstoned(&scrubbed), "{backend:?}: the expunge tombstoned the row");
        assert_eq!(ledger(e.raw.as_ref()).len(), 1, "{backend:?}: the expunge wrote the ledger");
        assert_every_path_refused(&e.raw, &format!("{backend:?} pre-erase copy"), &peer_copy);
        let after = e.store.get_drawer(ID).unwrap().expect("the scrubbed row stays");
        assert_eq!(after.content, "", "{backend:?}: the content stays erased");
        assert_eq!(Some(&scrubbed["tombstonedAt"]), sent_row(e.raw.as_ref(), ID).get("tombstonedAt"),
            "{backend:?}: tombstonedAt unchanged");
    }
}

/// Case 2: a peer's copy with a newer HLC always wins last-writer-wins, so an
/// edited copy, filed later and live (`tombstonedAt` null), arrives. Refused.
#[test]
fn a_newer_edited_copy_of_an_expunged_drawer_is_refused() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        let e = estate(backend);
        file(&e, ID);
        let mut newer = sent_row(e.raw.as_ref(), ID);
        expunge(&e, ID);
        newer.insert("content".into(), TypedValue::Text(format!("{CONTENT}, edited on the peer")));
        newer.insert("filedAt".into(), TypedValue::Timestamp(NOW + 10_000));
        newer.insert("tombstonedAt".into(), TypedValue::Null);
        assert_every_path_refused(&e.raw, &format!("{backend:?} newer copy"), &newer);
        assert_eq!(e.store.get_drawer(ID).unwrap().unwrap().content, "", "{backend:?}");
    }
}

/// The ledger alone: a ledgered drawer whose local row is gone is still
/// erased here, so an insert of it is refused and no row comes back.
#[test]
fn a_ledgered_drawer_with_no_local_row_is_refused() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        let e = estate(backend);
        file(&e, ID);
        let peer_copy = sent_row(e.raw.as_ref(), ID);
        expunge(&e, ID);
        e.raw.row_store().delete("drawers", &StoragePredicate::In(Column::new("drawers", "id"), spellings(ID))).unwrap();
        assert!(drawer_rows(e.raw.as_ref(), ID).is_empty());
        assert_every_path_refused(&e.raw, &format!("{backend:?} ledger only"), &peer_copy);
        assert!(drawer_rows(e.raw.as_ref(), ID).is_empty(), "{backend:?}: no row was written");
    }
}

/// The tombstone: a drawer erased by a peer (its erase arrived here as a
/// tombstoned row, which also ledgers its id) refuses the pre-erase copy, and
/// a repeated erase marker for it, since the drawer is already gone here.
#[test]
fn a_drawer_tombstoned_by_a_peer_erase_refuses_later_writes() {
    let e = estate(Backend::InMemory);
    file(&e, ID);
    let peer_copy = sent_row(e.raw.as_ref(), ID);
    let erase_marker = erase_marker(&peer_copy);
    send(&e.raw, Path::Upsert, "drawers", erase_marker.clone()).expect("a peer's erase of a never-accepted drawer lands");
    assert!(tombstoned(&sent_row(e.raw.as_ref(), ID)));
    assert_eq!(ledger_ids(e.raw.as_ref()), vec![ID.to_string()], "a peer's applied erase is ledgered here");
    assert_every_path_refused(&e.raw, "tombstone only, pre-erase copy", &peer_copy);
    assert_every_path_refused(&e.raw, "tombstone only, repeated erase marker", &erase_marker);
    // Each marker alone: `tombstonedAt` set with the state left active.
    let e = estate(Backend::InMemory);
    file(&e, ID);
    let peer_copy = sent_row(e.raw.as_ref(), ID);
    e.raw.row_store().update("drawers", BTreeMap::from([("tombstonedAt".to_string(), TypedValue::Timestamp(NOW + 400))]),
        &StoragePredicate::In(Column::new("drawers", "id"), spellings(ID))).unwrap();
    assert_every_path_refused(&e.raw, "tombstonedAt only", &peer_copy);
}

/// Spelling: the ledger holds the id as the erasing port spelled it (Swift
/// uppercase, Rust lowercase), and an inbound row may carry the other port's
/// spelling. Filed and erased under one letter case, written under the other, it
/// is refused by the ledger alone (the local row removed) and by the tombstone, in
/// both directions, on InMemory and on SQLite (whose TEXT comparison is binary, so
/// only the spelling set can match).
#[test]
fn an_erase_under_one_letter_case_refuses_a_write_under_the_other() {
    let upper = ID.to_uppercase();
    for backend in [Backend::InMemory, Backend::Sqlite] {
    for (erased_as, sent_as) in [(upper.as_str(), ID), (ID, upper.as_str())] {
        for keep_row in [true, false] {
            let e = estate(backend);
            file(&e, erased_as);
            let mut peer_copy = sent_row(e.raw.as_ref(), ID);
            expunge(&e, erased_as);
            assert_eq!(ledger(e.raw.as_ref())[0].get("drawer_id"), Some(&TypedValue::Text(erased_as.to_string())),
                "the ledger holds the spelling the expunge was given");
            if !keep_row {
                e.raw.row_store().delete("drawers", &StoragePredicate::In(Column::new("drawers", "id"), spellings(ID))).unwrap();
            }
            peer_copy.insert("id".into(), TypedValue::Text(sent_as.to_string()));
            assert_every_path_refused(&e.raw,
                &format!("{backend:?} erased as {erased_as}, sent as {sent_as}, row kept {keep_row}"), &peer_copy);
        }
    }
    }
}
