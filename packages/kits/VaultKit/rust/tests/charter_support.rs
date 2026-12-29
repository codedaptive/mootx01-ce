//! Estate and vault helpers shared by `integration/charter_and_provenance/*.rs` and
//! `integration/charter_hint_export.rs`; the integration program reaches this file by
//! `#[path]`.

#![allow(dead_code)]

use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}};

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

/// Fixed timestamp in milliseconds-since-epoch for determinism.
pub(crate) const NOW: i64 = 1_750_000_000_000;

/// Open a simple (non-provisioned) in-memory estate. No hint seeding.
pub(crate) fn open_simple(name: &str) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new"),
    );
    let handle = coord
        .open(store, OwnerCredentials::new(name), 0, 999)
        .expect("open");
    (coord, handle)
}

pub(crate) fn bridge(coord: &Arc<Mutex<EstateCoordinator>>) -> VaultBridge {
    VaultBridge::new(
        Arc::clone(coord),
        Box::new(ObsidianAdapter::new()),
        DrawerMapping::new("hint-prov-test", "test-v1"),
    )
}

/// Recall currently-believed drawers (all confirmation states, all trust levels).
pub(crate) fn current_drawers(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<locus_kit::drawer::Drawer> {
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

/// Temp vault directory for one test. The guard removes it on drop.
pub(crate) fn temp_vault(tag: &str) -> TempPath {
    TempPath::dir(&format!("vaultkit-hint-prov-{tag}"))
}

/// Walk all paths under `dir` recursively (files only).
pub(crate) fn walkdir_all(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                out.extend(walkdir_all(&p));
            } else {
                out.push(p);
            }
        }
    }
    out
}
