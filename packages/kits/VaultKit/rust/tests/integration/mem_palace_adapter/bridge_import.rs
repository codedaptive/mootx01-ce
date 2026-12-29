//! `VaultBridge::import_mem_palace` lands the fixture palace in an estate and skips it as unchanged on re-import.

use std::path::Path;
use std::sync::{Arc, Mutex};

use super::support::{open_one, FIXTURE_PALACE, NOW};
use vault_kit::{DrawerMapping, MemPalaceChromaAdapter, ObsidianAdapter, VaultBridge};

// MARK: - Bridge entry point

#[test]
fn import_mem_palace_fixture_palace_lands_in_estate_idempotent_on_reimport() {
    let (coord, handle) = open_one();
    let mut bridge = VaultBridge::new(
        Arc::new(Mutex::new(coord)),
        Box::new(ObsidianAdapter::new()),
        DrawerMapping::default(),
    );
    let adapter = MemPalaceChromaAdapter::new();

    let first = bridge
        .import_mem_palace(Path::new(FIXTURE_PALACE), &handle, NOW, &adapter, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("first import");
    // All 11 notes have non-empty content (I-5 fallbacks hold), so every
    // one captures; the 2 tunnel notes each carry one wikilink.
    assert_eq!(first.drawers_written, 11);
    assert_eq!(first.drawers_updated, 0);
    assert_eq!(first.items_skipped, 0);
    assert_eq!(first.tunnels_created, 2);
    assert_eq!(first.fdc_classified + first.fdc_unclassified, 11);

    // Idempotency: a re-import of the SAME content is now content-idempotent —
    // no supersession, no UUID rotation. All 11 lineages are active with
    // byte-identical content, so they land as skipped_unchanged rather than
    // updated. Tunnels are already present from the first import; no new ones
    // are created.
    let second = bridge
        .import_mem_palace(Path::new(FIXTURE_PALACE), &handle, NOW, &adapter, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("second import");
    assert_eq!(second.drawers_written, 0);
    assert_eq!(second.drawers_updated, 0);
    assert_eq!(second.drawers_skipped_unchanged, 11);
    assert_eq!(second.tunnels_created, 0);
}
