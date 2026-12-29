//! The estate, vault and bridge setup every privacy-tier test file in this folder shares.

use std::path::Path;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultBridge};

use crate::common::TempPath;

/// Fixed operation instant (ms) so receipt assertions are deterministic.
pub(super) const NOW: i64 = 1_765_000_000_000;

pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("vk-tier-tests"), 0, 100)
        .expect("open");
    (coord, handle)
}

pub(super) fn temp_vault(tag: &str) -> TempPath {
    TempPath::dir(&format!("vaultkit-tier-{tag}"))
}

/// Capture the shared four-drawer tier corpus: one drawer per sensitivity
/// value, identical content strings in both ports.
pub(super) fn capture_tier_corpus(coord: &EstateCoordinator, handle: &EstateHandle) {
    let tiers = [
        ("normal note", AdjectiveSensitivity::Normal),
        ("elevated note", AdjectiveSensitivity::Elevated),
        ("restricted note", AdjectiveSensitivity::Restricted),
        ("secret note", AdjectiveSensitivity::Secret),
    ];
    for (content, sensitivity) in tiers {
        let mut frame = CaptureFrame::new(
            content,
            CaptureChannel::Typed,
            "tiers",
            LatticeAnchor::udc("000"),
            "tier-tests",
            "test-v1",
        );
        frame.sensitivity = sensitivity;
        coord.capture(handle, frame, NOW).expect("capture");
    }
}

pub(super) fn bridge(coord: &Arc<Mutex<EstateCoordinator>>) -> VaultBridge {
    VaultBridge::new(
        Arc::clone(coord),
        Box::new(ObsidianAdapter::new()),
        DrawerMapping::new("tier-tests", "test-v1"),
    )
}

/// All `.md` file contents under a vault, concatenated.
pub(super) fn all_markdown(vault: &Path) -> String {
    let mut out = String::new();
    let mut stack = vec![vault.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().map(|e| e == "md").unwrap_or(false) {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    out.push_str(&text);
                    out.push('\n');
                }
            }
        }
    }
    out
}

pub(super) fn write_note(vault: &Path, rel: &str, text: &str) {
    let path = vault.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).expect("mkdir");
    std::fs::write(path, text).expect("write note");
}
