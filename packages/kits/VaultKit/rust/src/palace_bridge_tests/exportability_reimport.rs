use std::sync::Arc;

use genius_locus_kit::EncodeSpeed;
use locus_kit::adjectives::AdjectiveExportability;

use super::support::{current_drawers_all, make_exportability_chroma, open_estate, NOW};
use crate::palace_bridge::PalaceBridge;
use crate::test_support::TempPath;

// MARK: - Exportability-only changes
// must not be suppressed by the content-idempotent skip guard.

/// Security regression: a public→private exportability change
/// on otherwise-unchanged content must NOT be suppressed by the
/// content-idempotent skip guard.
///
/// Scenario:
///   1. Import with exportability=public  → drawer written, exportability=Public.
///   2. Re-import, same body, exportability=private → must NOT skip; must update
///      the drawer and flip its exportability bit to Private.
#[test]
fn exportability_change_not_skipped() {
    let temp_guard = TempPath::dir("vaultkit-exportability-skip");
    let temp = temp_guard.path();

    let (coordinator, handle) = open_estate();

    make_exportability_chroma(temp,"public");
    let first = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(temp, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert_eq!(first.drawers_written, 1, "first import must write the drawer");
    assert_eq!(first.drawers_skipped_unchanged, 0);

    let drawers = current_drawers_all(&coordinator, &handle);
    assert_eq!(drawers.len(), 1, "one drawer in estate after first import");
    assert_eq!(
        drawers[0].exportability(),
        AdjectiveExportability::Public,
        "drawer must be Public after first import"
    );

    make_exportability_chroma(temp,"private");
    let second = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(temp, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert_eq!(
        second.drawers_skipped_unchanged,
        0,
        "exportability public→private must NOT be skipped (codex 7c952932): \
         drawers_skipped_unchanged={} drawers_updated={}",
        second.drawers_skipped_unchanged,
        second.drawers_updated
    );
    assert_eq!(
        second.drawers_updated,
        1,
        "exportability-only change must produce drawers_updated=1"
    );

    // Verify the exportability bit flipped to Private.
    let after_second = current_drawers_all(&coordinator, &handle);
    assert_eq!(after_second.len(), 1);
    assert_eq!(
        after_second[0].exportability(),
        AdjectiveExportability::Private,
        "drawer exportability must be Private after re-import with exportability:private"
    );
}

/// Idempotency companion to `exportability_change_not_skipped`: when both
/// content and exportability are truly unchanged on re-import the skip guard
/// must fire.
///
/// This test uses a fresh two-step estate (no superseded predecessors) so the
/// tombstone set is empty and `drawers_skipped_unchanged` is the only path that
/// can absorb the row.
#[test]
fn unchanged_exportability_skipped() {
    let temp_guard = TempPath::dir("vaultkit-exportability-idempotent");
    let temp = temp_guard.path();

    let (coordinator, handle) = open_estate();

    make_exportability_chroma(temp,"private");
    let first = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(temp, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert_eq!(first.drawers_written, 1, "first import must write the drawer");

    let second = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(temp, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert_eq!(
        second.drawers_skipped_unchanged,
        1,
        "truly-unchanged re-import (same content + same exportability=private) \
         must be counted as skipped-unchanged: written={} updated={} \
         skipped_unchanged={} skipped_tombstoned={} items_skipped={}",
        second.drawers_written,
        second.drawers_updated,
        second.drawers_skipped_unchanged,
        second.drawers_skipped_tombstoned,
        second.items_skipped
    );
    assert_eq!(second.drawers_updated, 0);
}
