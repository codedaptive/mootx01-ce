//! The estate, vault and bridge helpers the idempotent-import tests share.

use std::path::Path;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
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
pub(super) const NOW: i64 = 1_765_000_000_000;

/// Open one in-memory estate and return the coordinator + handle.
pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"));
    let handle = coord
        .open(store, OwnerCredentials::new("vaultkit-idempotent-tests"), 0, 100)
        .expect("open");
    (coord, handle)
}

/// Write a minimal Markdown note to `vault/rel`.
pub(super) fn write_note(vault: &Path, rel: &str, text: &str) {
    let path = vault.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).expect("mkdir");
    std::fs::write(path, text).expect("write note");
}

/// Seed a one-note vault in a temp directory and return its guard. The guard
/// removes the directory when the calling test ends.
pub(super) fn seed_vault(tag: &str) -> TempPath {
    let vault = TempPath::dir(&format!("vaultkit-idempotent-{tag}"));
    write_note(
        vault.path(),
        "Chem/Aromatics.md",
        "---\nroom: research\n---\nA study of [[Benzene]] and its ring structure.\n",
    );
    vault
}

/// Recall currently-believed drawers (cluster A: active, both confirmed and
/// unconfirmed, all trust levels).
pub(super) fn current_drawers(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<locus_kit::drawer::Drawer> {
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

pub(super) fn bridge(coord: &Arc<Mutex<EstateCoordinator>>) -> VaultBridge {
    VaultBridge::new(
        Arc::clone(coord),
        Box::new(ObsidianAdapter::new()),
        DrawerMapping::new("vaultkit-idempotent-tests", "test-v1"),
    )
}
