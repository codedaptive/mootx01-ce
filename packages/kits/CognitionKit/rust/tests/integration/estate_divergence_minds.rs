//! Real-estate outcome proofs for `try_run_estate_divergence`. They open a real
//! `EstateCoordinator` over an `InMemoryDrawerStore`, so they are integration
//! tests. Twins of Swift `EstateDivergenceTests.swift` "disjoint minds diverge"
//! and "aligned minds converge".

use std::sync::Arc;

use cognition_kit::try_run_estate_divergence;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000;

fn open_estate(coord: &mut EstateCoordinator) -> EstateHandle {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    coord
        .open(store, OwnerCredentials::new("owner"), 0, 100)
        .unwrap()
}

fn capture(coord: &EstateCoordinator, h: &EstateHandle, room: &str) {
    let frame = CaptureFrame::new(
        "content",
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    );
    coord.capture(h, frame, NOW).unwrap();
}

fn all() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}

// CK-ED-1: two estates filed into disjoint rooms (philosophy vs cooking)
// diverge sharply.
#[test]
fn ck_ed1_disjoint_minds_diverge() {
    let mut coord = EstateCoordinator::new();
    let a = open_estate(&mut coord);
    let b = open_estate(&mut coord);
    for _ in 0..3 {
        capture(&coord, &a, "philosophy");
    }
    for _ in 0..3 {
        capture(&coord, &b, "cooking");
    }
    let mo = try_run_estate_divergence(&coord, &a, &b, all, NOW).expect("overlap");
    assert_eq!((mo.a_count, mo.b_count), (3, 3));
    assert!(
        mo.divergence.jensen_shannon > 0.5,
        "disjoint minds diverge, got {}",
        mo.divergence.jensen_shannon
    );
}

// CK-ED-2: two estates organized the same way converge (near-zero divergence).
#[test]
fn ck_ed2_aligned_minds_converge() {
    let mut coord = EstateCoordinator::new();
    let a = open_estate(&mut coord);
    let b = open_estate(&mut coord);
    capture(&coord, &a, "philosophy");
    capture(&coord, &b, "philosophy");
    let mo = try_run_estate_divergence(&coord, &a, &b, all, NOW).expect("overlap");
    assert_eq!((mo.a_count, mo.b_count), (1, 1));
    assert!(
        mo.divergence.jensen_shannon.abs() < 1e-5,
        "aligned minds converge, got {}",
        mo.divergence.jensen_shannon
    );
}
