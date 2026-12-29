// codechi:test rit
//! `EstateCoordinator::provider_upgrade_source_is_current`, the Rust twin of
//! Swift `PreferredWorkerControl.providerUpgradeSourceIsCurrent`: a queued
//! provider upgrade proceeds only while its source is still a fact-extraction
//! source (live; active cluster or superseded) at the same revision. Decayed,
//! withdrawn and expired sources are not sources.

use std::sync::Arc;

use genius_locus_kit::derivations::FactDerivationAdapter;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::{CaptureFrame, MutationKind};

const NOW: i64 = 1_700_000_000_000;

fn open() -> (EstateCoordinator, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let handle = coordinator
        .open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("provider-upgrade-source"), 0, 100)
        .expect("open");
    (coordinator, handle)
}

fn capture(coordinator: &EstateCoordinator, handle: &EstateHandle, body: &str) -> String {
    coordinator
        .capture(handle, CaptureFrame::new(body, CaptureChannel::Typed, "upgrade",
            LatticeAnchor::udc("000"), "test", "test"), NOW)
        .expect("capture")
        .id
}

/// The fact-extraction work key for the source as it stands now.
fn is_current(coordinator: &EstateCoordinator, handle: &EstateHandle, id: &str) -> bool {
    let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let source = coordinator.estate_for(handle).expect("estate").drawer_by_id(id).expect("read").expect("source");
    let work = FactDerivationAdapter::work_key(&estate_id, &source);
    coordinator.provider_upgrade_source_is_current(handle, &work).expect("check")
}

#[test]
fn upgrades_follow_the_fact_extraction_source_rule() {
    let (coordinator, handle) = open();
    let active = capture(&coordinator, &handle, "Jacke works at Kohler.");
    let superseded = capture(&coordinator, &handle, "Jacke works at Acme.");
    let withdrawn = capture(&coordinator, &handle, "Jacke works at Plexus.");
    coordinator.mutate_at(&handle, &superseded, MutationKind::Supersede, None, NOW).expect("supersede");
    coordinator.withdraw(&handle, &withdrawn, Some("fixture"), NOW).expect("withdraw");
    assert!(is_current(&coordinator, &handle, &active), "an active source is current");
    assert!(is_current(&coordinator, &handle, &superseded), "a superseded source is still a fact-extraction source");
    assert!(!is_current(&coordinator, &handle, &withdrawn), "a withdrawn source is not a fact-extraction source");
}
