// Swift twin: DrainCheckpointTests+RoomRollup.swift (coalescedRoomRollupMatchesAFullRecompute).
use std::collections::BTreeMap;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::time::Duration;

use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use crate::finisher_estate::FinisherEstate;

const NOW: i64 = 1_800_000_000_000;

fn merkle_roots(estate: &locus_kit::estate::Estate) -> BTreeMap<String, Option<String>> {
    let nodes = estate.node_store().unwrap();
    let mut roots = BTreeMap::new();
    let mut pending = vec![nodes.root_node().unwrap().unwrap()];
    while let Some(node) = pending.pop() {
        pending.extend(nodes.child_nodes(node.id).unwrap());
        roots.insert(node.id.to_string(), node.merkle_root.map(|root| format!("{root:?}")));
    }
    roots
}

fn encode_all(coord: &mut EstateCoordinator, handle: &EstateHandle) {
    coord.enqueue_missing_drawers(handle, None, NOW).unwrap();
    coord.corpus_for(handle).unwrap().await_ingest_drain_within(Duration::from_secs(180)).unwrap();
    coord.await_encode_drain(handle).unwrap();
}

#[test]
fn coalesced_room_rollup_matches_a_full_recompute() {
    const LIMIT: usize = 16;
    corpus_kit::with_content_drain_claim_limit_on_this_thread(LIMIT, || {
        let mut fixture = FinisherEstate::provision(10, 10, 0, false);
        let handle = fixture.handle;
        let coord = &mut fixture.coord;
        encode_all(coord, &handle);
        let estate = coord.estate_for(&handle).unwrap().clone();
        estate.recompute_all_merkle_roots(NOW).unwrap();
        estate.set_meta("merkle_rollup_pending", "none").unwrap();
        let corpus = coord.corpus_for(&handle).unwrap();
        let saw_deferral = Arc::new(AtomicBool::new(false));
        let observed = Arc::clone(&saw_deferral);
        let observed_estate = estate.clone();
        corpus.arm_ingest_failure_hook(Some(Box::new(move |_| {
            if observed_estate.meta("merkle_rollup_pending").unwrap().as_deref() == Some("1") {
                observed.store(true, Ordering::SeqCst);
            }
            Ok(())
        })));
        let frames = (0..LIMIT + 1).map(|i| {
            let mut frame = CaptureFrame::new(
                format!("second burst drawer {i} harbour ferry tide"), CaptureChannel::Typed,
                format!("room-{}", i % 10), LatticeAnchor::udc("000"), "drain", "deterministic");
            frame.wing = Some("bench".into());
            frame
        }).collect();
        coord.capture_batch(&handle, frames, NOW + 1_200_000).unwrap();
        encode_all(coord, &handle);
        corpus.arm_ingest_failure_hook(None);
        assert!(saw_deferral.load(Ordering::SeqCst), "the burst defers its room rollup");
        assert_eq!(estate.meta("merkle_rollup_pending").unwrap().as_deref(), Some("0"));
        let rolled = merkle_roots(&estate);
        assert!(rolled.values().filter(|root| root.is_some()).count() >= 12);
        estate.recompute_all_merkle_roots(NOW).unwrap();
        assert_eq!(rolled, merkle_roots(&estate));
    });
}
