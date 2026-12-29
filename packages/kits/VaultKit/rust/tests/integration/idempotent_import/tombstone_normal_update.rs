//! A superseded predecessor does not block a later re-import.

use std::sync::{Arc, Mutex};

use super::support::{bridge, open_one, write_note, NOW};
use crate::common::TempPath;

// MARK: - Superseded predecessors must not block re-import

#[test]
fn normal_update_not_blocked_by_tombstone_set() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));

    let vault = TempPath::dir("vaultkit-tombstone-b70");
    write_note(
        vault.path(),
        "Research/Note.md",
        "---\nroom: research\n---\nVersion one of the note.\n",
    );

    let r1 = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("v1 import");
    assert_eq!(r1.drawers_written, 1, "v1 must write a new drawer");
    assert_eq!(r1.drawers_skipped_tombstoned, 0, "no tombstones yet");

    // Step 2: import v2 (changed content) — supersession cascade fires.
    // drawer1 → Superseded; drawer2 created as Active. Update must succeed.
    write_note(
        vault.path(),
        "Research/Note.md",
        "---\nroom: research\n---\nVersion two of the note — content has changed.\n",
    );
    let r2 = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("v2 import");
    assert_eq!(r2.drawers_updated, 1, "v2 must supersede v1");
    assert_eq!(
        r2.drawers_skipped_tombstoned, 0,
        "content update must not produce a tombstone skip"
    );

    // Step 3: import v3 (changed content again). Must update, not be skipped as
    // tombstoned.
    write_note(
        vault.path(),
        "Research/Note.md",
        "---\nroom: research\n---\nVersion three of the note — second content update.\n",
    );
    let r3 = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("v3 import");
    assert_eq!(
        r3.drawers_updated, 1,
        "v3 must update (not be skipped as tombstoned); written={} updated={} tombstoned={}",
        r3.drawers_written, r3.drawers_updated, r3.drawers_skipped_tombstoned
    );
    assert_eq!(
        r3.drawers_skipped_tombstoned, 0,
        "superseded predecessor must NOT land in tombstone set — b70cce13 fix"
    );
}
