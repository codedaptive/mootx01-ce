//! A fresh estate settles its span debt through keyed centroid folds, with no
//! full container-centroid rebuild.

use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::DutyKind;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::{encode_all, open_estate};

/// A fresh estate is born owing no container-centroid rebuild: every source arrives through a keyed
/// fold (the encode rider, the span batches), so taking it through capture, the encode drain and
/// a span settle runs no full rebuild, and its centroids are the ones a full rebuild computes.
/// Guards against a fresh estate reading as owed a rebuild from its first open.
// 130 SQLite captures cross two default span-batch boundaries.
#[test]
fn a_fresh_estate_settles_without_a_full_centroid_rebuild() {
    let wall = || substrate_types::epoch_millis::epoch_millis_from_secs(
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64());
    let (dir, registry) = open_estate(0);
    let handle = registry.default.handle;
    let mut coord = registry.coord.lock().unwrap();
    assert!(!coord.container_centroids_owed(&handle).unwrap(), "an estate born empty owes nothing");
    let _ = coord.duty_debt_at(&handle, DutyKind::SpanEncode, wall());
    // 130 sources revisit all five rooms across default-sized span batches.
    const FRAME_COUNT: usize = 130;
    let frames = (0..FRAME_COUNT).map(|i| {
        let mut frame = CaptureFrame::new(&format!("fresh drawer {i} harbour ferry tide lantern"), CaptureChannel::Typed,
            &format!("room-{}", i % 5), LatticeAnchor::udc("000"), "drain", "deterministic");
        frame.wing = Some("bench".into());
        frame
    }).collect();
    coord.capture_batch(&handle, frames, wall()).unwrap();
    let _ = coord.duty_debt_at(&handle, DutyKind::SpanEncode, wall());
    assert!(!coord.container_centroids_owed(&handle).unwrap(), "a capture owes no rebuild: its vectors fold keyed");
    encode_all(&mut coord, &handle);
    let rebuilds = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = rebuilds.clone();
    coord.set_centroid_rebuild_progress_observer(&handle, Some(Arc::new(move |_: &genius_locus_kit::coordinator::CentroidRebuildProgress| {
        counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    })));
    let mut paid_batches = Vec::new();
    coord.pay_duty_until_settled_with(&handle, DutyKind::SpanEncode, wall(), |report| paid_batches.push(report.units_paid)).unwrap();
    let batch_size = genius_locus_kit::EstateCoordinator::DEFAULT_ENCODER_BATCH;
    let mut expected_batches = vec![batch_size; FRAME_COUNT / batch_size];
    if FRAME_COUNT % batch_size != 0 { expected_batches.push(FRAME_COUNT % batch_size); }
    // The Swift twin asserts no paid-batch split, so this assertion has no Swift twin.
    assert_eq!(paid_batches, expected_batches, "keyed centroids fold across multiple span batches");
    assert_eq!(rebuilds.load(std::sync::atomic::Ordering::SeqCst), 0, "the span settle ran no full rebuild");
    assert!(!coord.container_centroids_owed(&handle).unwrap());

    let read = |coord: &genius_locus_kit::EstateCoordinator| -> Vec<(String, f64)> {
        coord.query_container_signal(&handle, "fresh drawer harbour ferry", &locus_kit::filter::Filter::All(vec![]), 16, None)
            .unwrap().items.into_iter().map(|item| (item.id, item.score)).collect()
    };
    let folded = read(&coord);
    assert!(!folded.is_empty(), "the folded centroids answer a container read");
    coord.rebuild_all_container_centroid_lanes(&handle, wall(), usize::MAX).unwrap();
    let rebuilt = read(&coord);
    assert_eq!(folded.iter().map(|r| &r.0).collect::<Vec<_>>(), rebuilt.iter().map(|r| &r.0).collect::<Vec<_>>(),
        "the same containers in the same order");
    assert!(folded.iter().zip(&rebuilt).all(|(a, b)| (a.1 - b.1).abs() < 1e-4), "{folded:?} vs {rebuilt:?}");
    drop(coord);
    drop(registry);
}
