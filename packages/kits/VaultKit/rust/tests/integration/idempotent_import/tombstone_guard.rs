//! Re-import after a withdraw (cluster B) or an expunge (cluster C) does not resurrect the note.

use std::sync::{Arc, Mutex};

use super::support::{bridge, current_drawers, open_one, seed_vault, NOW};


#[test]
fn reimport_after_withdraw_does_not_resurrect() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let vault = seed_vault("withdraw");

    let first = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("first import");
    assert_eq!(first.drawers_written, 1, "first import must write the drawer");
    assert_eq!(first.drawers_updated, 0);

    let active = current_drawers(&coord.lock().unwrap(), &handle);
    assert_eq!(active.len(), 1, "one active drawer before withdraw");
    let row_id = active[0].id.clone();
    coord
        .lock()
        .unwrap()
        .withdraw(&handle, &row_id, Some("test-withdrawal"), NOW)
        .expect("withdraw");

    let after_withdraw = current_drawers(&coord.lock().unwrap(), &handle);
    assert!(after_withdraw.is_empty(), "no active drawers after withdraw");

    let second = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("second import");
    assert_eq!(
        second.drawers_written, 0,
        "withdrawn note must NOT be resurrected on re-import (cluster B)"
    );
    assert_eq!(second.drawers_updated, 0);
    assert_eq!(
        second.drawers_skipped_tombstoned, 1,
        "withdrawn lineage must be counted as skipped-tombstoned"
    );

    let after_reimport = current_drawers(&coord.lock().unwrap(), &handle);
    assert!(
        after_reimport.is_empty(),
        "estate must remain empty after re-import of withdrawn lineage"
    );
}

// MARK: - Cluster C: erased/tombstoned (expunge / moot_erase_memory)

#[test]
fn reimport_after_expunge_does_not_resurrect() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let vault = seed_vault("expunge");

    let first = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("first import");
    assert_eq!(first.drawers_written, 1, "first import must write the drawer");

    let active = current_drawers(&coord.lock().unwrap(), &handle);
    assert_eq!(active.len(), 1, "one active drawer before expunge");
    let row_id = active[0].id.clone();
    coord
        .lock()
        .unwrap()
        .expunge(&handle, &row_id, "test-expunge", true, NOW, locus_kit::adjectives::AdjectiveSensitivity::Elevated, false)
        .expect("expunge");

    let after_expunge = current_drawers(&coord.lock().unwrap(), &handle);
    assert!(after_expunge.is_empty(), "no active drawers after expunge");

    let second = bridge(&coord)
        .import_vault(vault.path(), &handle, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("second import");
    assert_eq!(
        second.drawers_written, 0,
        "erased note must NOT be resurrected on re-import — cluster C gap (moot_erase_memory)"
    );
    assert_eq!(second.drawers_updated, 0);
    assert_eq!(
        second.drawers_skipped_tombstoned, 1,
        "erased lineage must be counted as skipped-tombstoned"
    );

    let after_reimport = current_drawers(&coord.lock().unwrap(), &handle);
    assert!(
        after_reimport.is_empty(),
        "estate must remain empty after re-import of erased (expunged) lineage"
    );
}
