// codechi:test rit
//! A storage with no ledger table still writes and applies a peer erase.

use persistence_kit::*;

use super::support::{NOW, Backend, Path, PATHS, send, assert_refused, minimal_on, minimal_drawer};

// A storage without the ledger (LOCUSKIT_SPEC § R-7, A storage with no ledger table)

/// A storage whose schema has no `erasure_ledger` (the seam wraps any base)
/// reads no drawer as ledgered: the backend's own unknown-table error is the
/// one the guard reads as "no ledger", on InMemory and on SQLite. A
/// never-erased drawer writes on every path; the tombstone check still runs,
/// so a tombstoned local row still refuses.
#[test]
fn a_storage_without_the_ledger_still_writes_a_never_erased_drawer() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for path in PATHS {
            let m = minimal_on(backend, false);
            send(&m.raw, path, "drawers", minimal_drawer("live", None))
                .unwrap_or_else(|error| panic!("{backend:?} {path:?}: {error:?}"));
            assert_eq!(m.raw.row_store().count("drawers", None).unwrap(), 1, "{backend:?} {path:?}");
        }
        let m = minimal_on(backend, false);
        m.raw.row_store().insert("drawers", minimal_drawer("", Some(NOW))).unwrap();
        for path in PATHS {
            assert_refused(&format!("{backend:?} {path:?} tombstoned, no ledger table"),
                send(&m.raw, path, "drawers", minimal_drawer("resurrected", None)));
        }
        assert_eq!(m.raw.row_store().query("drawers", None, &[], None, None).unwrap()[0].get("content"),
            Some(&TypedValue::Text(String::new())), "{backend:?}: the tombstoned row is untouched");
    }
}

/// A storage whose schema declares no `erasure_ledger` still applies a peer's
/// erase: recording skips on the backend's own unknown-table error only.
#[test]
fn a_storage_without_the_ledger_still_applies_a_peer_erase() {
    for backend in [Backend::InMemory, Backend::Sqlite] {
        for path in PATHS {
            let m = minimal_on(backend, false);
            // An upsert erases a held live drawer; an insert arrives for an
            // id with no local row.
            if matches!(path, Path::Upsert | Path::UpsertInTransaction | Path::UpsertThroughCeiling) {
                m.raw.row_store().insert("drawers", minimal_drawer("live", None)).unwrap();
            }
            send(&m.raw, path, "drawers", minimal_drawer("", Some(NOW)))
                .unwrap_or_else(|error| panic!("{backend:?} {path:?}: {error:?}"));
            assert_eq!(m.raw.row_store().query("drawers", None, &[], None, None).unwrap()[0].get("tombstonedAt"),
                Some(&TypedValue::Timestamp(NOW)), "{backend:?} {path:?}: the erase applied");
        }
    }
}
