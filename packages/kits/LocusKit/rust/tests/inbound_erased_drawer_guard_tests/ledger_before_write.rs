// codechi:test rit
//! The ledger entry is inserted before the write.

use locus_kit::inbound_sync::InboundSyncStorage;
use persistence_kit::*;

use super::support::{ID, Backend, estate, file, drawer_rows, sent_row, assert_every_path_refused, erase_marker, ledger_ids};

// The ledger entry is inserted before the write (R-7)

/// A peer's erase marker sent by `insert_sync` for a drawer held here live: the
/// guards pass (the drawer is neither ledgered nor gone, and was never
/// accepted), the ledger entry is inserted, and the insert then fails on the
/// held row's primary key. Inside a caller's transaction block that catches
/// the error and commits, the entry commits: the drawer is erased here from
/// then on, and a later copy is refused. An entry recorded after the write
/// would never have been inserted. Fails closed: the held row stays as it was.
#[test]
fn a_peer_erase_whose_write_fails_inside_a_caught_block_stays_ledgered() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        let label = format!("{backend:?}");
        let e = estate(backend);
        file(&e, ID);
        let peer_copy = sent_row(e.raw.as_ref(), ID);
        let held = drawer_rows(e.raw.as_ref(), ID);
        let seam = InboundSyncStorage::new(e.raw.clone(), crate::support::fixed_clock::fixed_clock());
        let mut caught = Ok(());
        seam.transaction(IsolationLevel::Serializable, &mut |txn| {
            caught = txn.row_store().insert_sync("drawers", erase_marker(&peer_copy)).map(|_| ());
            Ok(())
        }).unwrap_or_else(|error| panic!("{label}: the caller's block commits: {error:?}"));
        assert!(caught.is_err(), "{label}: the insert failed on the held row's key");
        assert_eq!(drawer_rows(e.raw.as_ref(), ID), held, "{label}: the held row is as it was");
        assert_eq!(ledger_ids(e.raw.as_ref()), vec![ID.to_string()], "{label}: the erase is ledgered");
        assert_every_path_refused(&e.raw, &format!("{label} later copy"), &peer_copy);
    }
}
