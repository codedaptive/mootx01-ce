// codechi:test rit
//! Import classification belongs to the GeniusLocusKit capture seam (R-118).
//!
//! `DrawerMapping` no longer carries a classify-on-import switch. A note with
//! no frontmatter `udc` reaches the seam as the `"000"` sentinel with non-empty
//! content, and the seam classifies it through EideticLib before the drawer is
//! filed. This test pins that behaviour through the shipped import surface,
//! `VaultBridge::import_vault`, and reads the stored drawer back.
//!
//! Pairs with the Swift `importedDrawerClassifiedBySeam` (R-14). R-118 records
//! that the Rust port has no pin, so this new test is the Rust gate.

use std::path::Path;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle, EncodeSpeed};
use locus_kit::{
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
};
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultBridge};

use crate::common;
use common::TempPath;

/// Fixed operation instant (ms-since-epoch) so tests are deterministic.
const NOW: i64 = 1_765_000_000_000;

/// Open one in-memory estate and return the coordinator + handle.
///
/// Duplicated locally: `rust/tests/` has no shared support module, so every
/// integration test file carries its own fixtures.
fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("vaultkit-seam-classification-tests"), 0, 100)
        .expect("open");
    (coord, handle)
}

/// Write a Markdown note to `vault/rel`.
fn write_note(vault: &Path, rel: &str, text: &str) {
    let path = vault.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).expect("mkdir");
    std::fs::write(path, text).expect("write note");
}

/// Seed a one-note vault in a temp directory and return its guard. The guard
/// removes the directory when the calling test ends.
///
/// The note has no frontmatter `udc`, so VaultKit's own counters see it as
/// unclassified. The body is exactly `chemistry`, which the shared lookup
/// vector `chemistry_single_token` resolves to `540`.
fn seed_vault(tag: &str) -> TempPath {
    let vault = TempPath::dir(&format!("vaultkit-seam-classification-{tag}"));
    write_note(
        vault.path(),
        "Chem/Chemistry.md",
        "---\nroom: research\n---\nchemistry",
    );
    vault
}

/// Recall currently-believed drawers (active, confirmed and unconfirmed, all
/// trust levels).
fn current_drawers(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<locus_kit::drawer::Drawer> {
    let frame = RecallFrame {
        filter_chain: vec![
            Filter::CurrentlyBelieve,
            Filter::Any(vec![
                Filter::UserConfirmed,
                Filter::Unconfirmed,
                Filter::AutomatedConfirmedOnly,
            ]),
            Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
        ],
        hydration_level: HydrationLevel::Full,
        limit: Some(10_000_000),
        ordering: Ordering::ByEventTimeDesc,
        as_of: None,
        trace_limit: None,
    };
    coord.recall(handle, frame, NOW).expect("recall")
}

#[test]
fn imported_drawer_classified_by_seam() {
    let (coord, handle) = open_one();
    let coord = Arc::new(Mutex::new(coord));
    let vault = seed_vault("chemistry");

    let report = VaultBridge::new(
        Arc::clone(&coord),
        Box::new(ObsidianAdapter::new()),
        DrawerMapping::default(),
    )
    .import_vault(vault.path(), &handle, NOW, None, EncodeSpeed::Foreground)
    .expect("import");

    // VaultKit's own counters: no frontmatter udc, so the
    // receipt counts the note as unclassified and none as pre-classified.
    assert_eq!(report.drawers_written, 1, "the note must land as one new drawer");
    assert_eq!(report.fdc_classified, 0, "no frontmatter udc, so nothing is pre-classified");
    assert_eq!(report.fdc_unclassified, 1, "no frontmatter udc, so the note counts as unclassified");

    let drawers = current_drawers(&coord.lock().unwrap(), &handle);
    assert_eq!(drawers.len(), 1, "exactly one believed drawer must be stored");
    assert_eq!(
        drawers[0].udc_code, "540",
        "the GLK capture seam must classify `chemistry` as 540; got {:?}",
        drawers[0].udc_code
    );
}
