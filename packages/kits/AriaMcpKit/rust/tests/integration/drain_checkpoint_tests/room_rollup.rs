use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::{encode_all, open_estate, NOW};

/// Every node's stored Merkle root, walked from the estate root.
fn merkle_roots(estate: &locus_kit::estate::Estate) -> std::collections::BTreeMap<String, Option<String>> {
    let nodes = estate.node_store().expect("node store");
    let mut out = std::collections::BTreeMap::new();
    let mut pending = vec![nodes.root_node().unwrap().expect("root")];
    while let Some(node) = pending.pop() {
        out.insert(node.id.to_string(), node.merkle_root.map(|r| format!("{r:?}")));
        pending.extend(nodes.child_nodes(node.id).unwrap());
    }
    out
}

#[test]
fn a_burst_across_drain_claims_clears_the_rollup_flag_and_keeps_full_recompute_roots() {
    use std::sync::atomic::{AtomicBool, Ordering};

    const LIMIT: usize = 16;
    corpus_kit::with_content_drain_claim_limit_on_this_thread(LIMIT, || {
        let (dir, registry) = open_estate(10);
        let handle = registry.default.handle;
        let mut coord = registry.coord.lock().unwrap();
        encode_all(&mut coord, &handle);
        let estate = coord.estate_for(&handle).unwrap().clone();
        estate.recompute_all_merkle_roots(NOW).unwrap();
        let corpus = coord.corpus_for(&handle).expect("registered corpus");
        let saw_deferred_rollup = Arc::new(AtomicBool::new(false));
        let observed = Arc::clone(&saw_deferred_rollup);
        let observed_estate = estate.clone();
        corpus.arm_ingest_failure_hook(Some(Box::new(move |_| {
            if observed_estate.meta("merkle_rollup_pending").unwrap().as_deref() == Some("1") {
                observed.store(true, Ordering::SeqCst);
            }
            Ok(())
        })));
        let frames = (0..LIMIT + 1).map(|i| {
            let mut frame = CaptureFrame::new(&format!("second burst drawer {i} harbour ferry tide"),
                CaptureChannel::Typed, &format!("room-{}", i % 10), LatticeAnchor::udc("000"), "drain", "deterministic");
            frame.wing = Some("bench".into());
            frame
        }).collect();
        coord.capture_batch(&handle, frames, NOW).unwrap();
        encode_all(&mut coord, &handle);
        corpus.arm_ingest_failure_hook(None);
        assert!(saw_deferred_rollup.load(Ordering::SeqCst), "the burst must defer the room rollup while its jobs drain");
        assert_eq!(estate.meta("merkle_rollup_pending").unwrap().as_deref(), Some("0"), "the rollup flag is clear after the drain");
        let rolled = merkle_roots(&estate);
        assert!(rolled.values().filter(|r| r.is_some()).count() >= 12, "estate, wing and rooms carry roots: {rolled:?}");
        estate.recompute_all_merkle_roots(NOW).unwrap();
        assert_eq!(rolled, merkle_roots(&estate), "the roots after the drain are the full recompute's");
        drop(coord);
        drop(registry);
        drop(dir);
    });
}
