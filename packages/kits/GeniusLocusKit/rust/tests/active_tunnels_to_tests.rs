// codechi:test rit
//! `EstateCoordinator::active_tunnels_to`, the Rust twin of Swift
//! `GeniusLocusKit.activeTunnels(in:to:)`: tunnels whose target is the drawer,
//! not tombstoned, lifecycle active and not retired, oldest `filed_at` first.

use std::sync::Arc;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame};
use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};

const NOW: i64 = 1_700_000_000_000;

fn open() -> (EstateCoordinator, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let handle = coordinator
        .open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("active-tunnels-to"), 0, 100)
        .expect("open");
    (coordinator, handle)
}

fn drawer(coordinator: &EstateCoordinator, handle: &EstateHandle, body: &str) -> String {
    coordinator
        .capture(handle, CaptureFrame::new(body, CaptureChannel::Typed, "edges",
            LatticeAnchor::udc("000"), "test", "test"), NOW)
        .expect("capture")
        .id
}

fn edge(coordinator: &EstateCoordinator, handle: &EstateHandle, from: &str, to: &str,
        lifecycle: TunnelLifecycle, filed_at: i64) -> String {
    let mut frame = TunnelCaptureFrame::new("wing", "edges", "wing", "edges", "supersedes", "test");
    frame.source_drawer_id = Some(from.into());
    frame.target_drawer_id = Some(to.into());
    frame.kind = TunnelKind::Supersedes;
    frame.lifecycle = lifecycle;
    coordinator.capture_tunnel(handle, frame, filed_at).expect("capture tunnel").id
}

#[test]
fn returns_active_incoming_edges_oldest_first() {
    let (coordinator, handle) = open();
    let target = drawer(&coordinator, &handle, "target");
    let newer = drawer(&coordinator, &handle, "newer successor");
    let older = drawer(&coordinator, &handle, "older successor");
    let other = drawer(&coordinator, &handle, "other target");
    // Filed newest first so store order and filed_at order disagree.
    let newer_edge = edge(&coordinator, &handle, &newer, &target, TunnelLifecycle::Active, NOW + 2_000);
    let older_edge = edge(&coordinator, &handle, &older, &target, TunnelLifecycle::Active, NOW + 1_000);
    // Excluded: an outgoing edge, another target, and an unreviewed proposal.
    edge(&coordinator, &handle, &target, &newer, TunnelLifecycle::Active, NOW);
    edge(&coordinator, &handle, &older, &other, TunnelLifecycle::Active, NOW);
    edge(&coordinator, &handle, &newer, &target, TunnelLifecycle::Proposed, NOW);

    let ids = coordinator.active_tunnels_to(&handle, &target).expect("incoming edges")
        .into_iter().map(|tunnel| tunnel.id).collect::<Vec<_>>();
    assert_eq!(ids, vec![older_edge, newer_edge]);
    assert!(coordinator.active_tunnels_to(&handle, "no-such-drawer").expect("empty read").is_empty());
}

#[test]
fn retired_edges_are_not_active() {
    let (coordinator, handle) = open();
    let target = drawer(&coordinator, &handle, "target");
    let successor = drawer(&coordinator, &handle, "successor");
    let retired = edge(&coordinator, &handle, &successor, &target, TunnelLifecycle::Active, NOW);
    coordinator.retire_tunnel(&handle, &retired, "test", NOW / 1_000).expect("retire tunnel");
    assert!(coordinator.active_tunnels_to(&handle, &target).expect("incoming edges").is_empty());
}

#[test]
fn a_closed_handle_is_refused() {
    let (mut coordinator, handle) = open();
    let target = drawer(&coordinator, &handle, "target");
    coordinator.close(&handle).expect("close");
    assert!(coordinator.active_tunnels_to(&handle, &target).is_err());
}
