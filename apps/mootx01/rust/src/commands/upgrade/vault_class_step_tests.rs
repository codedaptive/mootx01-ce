// codechi:test rit
//! The vault-class step on a fixture SQLite estate (never a live one): a
//! drawer vault import captured before the mark gains the vault-class bit, a
//! JSON-import drawer does not, and a second run changes nothing.

use super::*;
use locus_kit::drawer_operational::{CaptureChannel, DrawerFeatureFlags};

mod support;
use support::*;

#[test]
fn the_step_marks_earlier_vault_imports_once_on_a_fixture_estate() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("estate.sqlite");
    {
        let estate = crate::commands::preference::open_estate(&path).unwrap();
        // An earlier vault note with no mark, one carrying bit 18, and a
        // JSON-imported record carrying bit 18 (not vault import, so it is
        // left alone).
        let locked = DrawerFeatureFlags::IS_LOCKED_ZONE;
        for (content, added_by, flags) in [("an earlier vault note", vault_kit::drawer_mapping::DEFAULT_ADDED_BY, 0),
                                           ("a vault note marked on bit 18", "vault-author", locked),
                                           ("a JSON-imported record", "jsonimportbridge-import", locked)] {
            let mut frame = locus_kit::frames::CaptureFrame::new(content, CaptureChannel::ImportedFile, "fixtures",
                locus_kit::estate_types::LatticeAnchor::udc("000"), added_by, "fixture-model");
            frame.feature_flags = flags;
            estate.coordinator.capture(&estate.handle, frame, 1_790_000_000_000).unwrap();
        }
    }
    let vault_class = DrawerFeatureFlags::IS_VAULT_CLASS;
    let locked = DrawerFeatureFlags::IS_LOCKED_ZONE;
    let before = stored_bitmaps(&path);
    assert!(before.values().all(|bitmap| bitmap & vault_class == 0));
    assert_ne!(before["vault-author"] & locked, 0);

    assert!(vault_class_backfill_in(&sqlite(&path)).is_ok());
    let after = stored_bitmaps(&path);
    let vault = vault_kit::drawer_mapping::DEFAULT_ADDED_BY;
    assert_eq!(after[vault], before[vault] | vault_class);
    assert_eq!(after["vault-author"], before["vault-author"] | vault_class, "bit 30 is added and bit 18 stays set");
    assert_ne!(after["vault-author"] & locked, 0, "no upgrade step touches bit 18 (ruling R2 A)");
    assert_eq!(after["jsonimportbridge-import"], before["jsonimportbridge-import"]);

    assert!(vault_class_backfill_in(&sqlite(&path)).is_ok());
    assert_eq!(stored_bitmaps(&path), after);
}
