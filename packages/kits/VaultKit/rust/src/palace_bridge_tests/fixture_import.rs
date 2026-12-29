use std::sync::Arc;

use genius_locus_kit::EncodeSpeed;

use super::support::{fixture_palace_root, open_estate, NOW};
use crate::palace_bridge::PalaceBridge;

#[test]
fn fixture_import_basic() {
    let palace_root = fixture_palace_root();
    let (coordinator, handle) = open_estate();
    let report = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert!(report.drawers_written > 0, "expected drawers_written > 0");
    assert!(report.tunnels_created > 0, "expected tunnels_created > 0");
    assert_eq!(report.drawers_updated, 0);
}

#[test]
fn fixture_import_idempotent() {
    let palace_root = fixture_palace_root();
    let (coordinator, handle) = open_estate();
    let first = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    let second = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert_eq!(second.drawers_written, 0);
    assert_eq!(second.drawers_updated, 0);
    assert_eq!(
        second.drawers_skipped_unchanged,
        first.drawers_written + first.drawers_updated
    );
}

#[test]
fn tunnel_dedup_on_reimport() {
    let palace_root = fixture_palace_root();
    let (coordinator, handle) = open_estate();
    let first = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    let second = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    assert_eq!(second.tunnels_created, 0, "re-import must not duplicate tunnels");
    assert!(first.tunnels_created > 0, "first import must create tunnels");
}
