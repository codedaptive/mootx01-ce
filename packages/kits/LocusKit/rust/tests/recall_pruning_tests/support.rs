//! The SQLite estate fixture shared by the recall pruning tests.

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate::Estate;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::frames::CaptureFrame;
use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_700_000_000;

// ---------------------------------------------------------------------------
// Test infrastructure (SQLite round-trip)
// ---------------------------------------------------------------------------

/// A SQLite path inside a per-test scratch directory. The directory, and the
/// `-wal` / `-shm` siblings inside it, are removed when the guard drops. Bind
/// the guard before any estate built on `path`: locals drop in reverse order,
/// so the estate closes before the directory goes.
pub(super) struct TempDb {
    path: String,
    _scratch: ScratchDir,
}

impl TempDb {
    pub(super) fn new() -> Self {
        let scratch = ScratchDir::new("recall-pruning");
        let path = scratch.file("lk_prune_test.db");
        TempDb { path, _scratch: scratch }
    }

    fn path(&self) -> &str {
        &self.path
    }
}

/// Open a fresh SQLite-backed estate.
pub(super) fn make_sqlite_estate(db: &TempDb) -> Estate {
    use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
    use std::sync::Arc;
    let store = Arc::new(SqliteDrawerStore::from_path(db.path(), NOW, None, 5.0).unwrap());
    Estate::create(store, OwnerCredentials::new("o"), None).unwrap()
}

/// Capture a drawer with a specific `feature_flags` bitmask.
///
/// `DrawerFeatureFlags` constants are pre-shifted (e.g. `HAS_VOICE = 1 << 13`),
/// so storing them directly in `frame.feature_flags` lands the correct bits in
/// the `0xFFF000` feature region of the resulting operational bitmap — the same
/// OR-merge capture uses (cookbook §2.4).
///
/// Freshly captured drawers are `Unconfirmed`. The recall frames in these tests
/// include `Filter::Unconfirmed` to suppress the default `UserConfirmed`
/// insertion, admitting these drawers. The prune decision is orthogonal to the
/// confirmation axis.
pub(super) fn capture_with_flags(estate: &Estate, content: &str, room: &str, flags: i64, ts: i64) {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("5"),
        "alice",
        "test-v1",
    );
    frame.feature_flags = flags;
    estate.capture(frame, ts).unwrap();
}
