use std::sync::Arc;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

const NOW_MS: i64 = 1_720_000_000_000;

fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MS, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("dreaming-test-owner"), 0, 100)
        .expect("open estate");
    (coord, handle)
}

fn capture_drawers(coord: &mut EstateCoordinator, handle: &EstateHandle, count: usize) -> Vec<String> {
    (0..count)
        .map(|i| {
            let frame = CaptureFrame::new(
                format!("dreaming-test-drawer-{i}"),
                CaptureChannel::Typed,
                "dreaming-test-room",
                LatticeAnchor::udc("0"),
                "dreaming-queue-tests",
                "test-embed-v1",
            );
            coord.capture(handle, frame, NOW_MS + i as i64).expect("capture").id
        })
        .collect()
}

fn external_recall_request() -> GLKRecallRequest {
    GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        50,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::External,
    )
}

#[test]
fn t6_r06_sequential_enqueues_at_one_instant_produce_strictly_increasing_submitted_at() {
    let (mut coord, handle) = open_one();
    capture_drawers(&mut coord, &handle, 3);
    let instant = NOW_MS + 3_600_000;

    for _ in 0..2 {
        coord
            .recall_scored(&handle, external_recall_request(), instant)
            .expect("recall_scored");
    }

    let jobs = coord
        .dreaming_queue_drain(&handle, instant as f64 / 1000.0)
        .expect("dreaming queue must be mounted to drain");
    assert_eq!(jobs.len(), 2);

    let mut stamps: Vec<(i64, i32)> = jobs
        .iter()
        .map(|(job, _)| (job.submitted_at.physical_time, job.submitted_at.logical_count))
        .collect();
    stamps.sort();
    // Each recall sends its recall-trace job, then its dreaming item, on the
    // queue's one HLC: the trace jobs take logical counts 0 and 2.
    assert_eq!(stamps, vec![(NOW_MS + 3_600_000, 1), (NOW_MS + 3_600_000, 3)]);
}
