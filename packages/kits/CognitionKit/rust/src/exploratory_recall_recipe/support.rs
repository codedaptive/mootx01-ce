//! Test setup for exploratory_recall_recipe: the fixtures and helpers its tests share.

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::tunnel::Tunnel;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) const WING: &str = "study";

// Long walk so visit frequencies are stable.
pub(super) const LEN: usize = 20_000;

// Canonical UUID strings for test drawers (deterministic; no random UUIDs).
pub(super) const SEED_ID: &str = "00000000-0000-0000-0000-000000000001";

pub(super) const A_ID: &str = "00000000-0000-0000-0000-000000000002";

pub(super) const B_ID: &str = "00000000-0000-0000-0000-000000000003";

pub(super) const C_ID: &str = "00000000-0000-0000-0000-000000000004";

pub(super) fn coord_with_parent() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap();
    (coord, h)
}

pub(super) fn add_directed_edge(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    id: &str,
    src: &str,
    tgt: &str,
) {
    let mut t = Tunnel::new(
        id.to_string(),
        WING.to_string(),
        "r".to_string(),
        WING.to_string(),
        "r".to_string(),
        "relates".to_string(),
        "user".to_string(),
        NOW,
    );
    t.source_drawer_id = Some(src.to_string());
    t.target_drawer_id = Some(tgt.to_string());
    coord.estate_for(h).unwrap().add_tunnel(&t).unwrap();
}
