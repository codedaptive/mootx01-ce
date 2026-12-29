use std::sync::Arc;
use crate::coordinator::{EstateCoordinator, QueuedJobOutcome, RecallTraceJob};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

#[test]
fn write_queued_recall_traces_blocks_non_iso_recalled_at() {
    let now = 1_709_620_000_250;
    let store = Arc::new(InMemoryDrawerStore::new(now, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store.clone(), OwnerCredentials::new("trace-test"), 0, 100).unwrap();
    let drawer = coord.capture(&handle, CaptureFrame::new("trace drawer", CaptureChannel::Typed,
        "test room", LatticeAnchor::udc("0"), "trace-test", "test-v1"), now).unwrap();
    let payload = serde_json::json!({
        "rows": [{"id": "00000000-0000-4000-8000-000000000001", "target": drawer.id,
            "recalled_at": "not-a-timestamp", "score": null, "operational_bitmap": 0,
            "door": null, "composition": null, "lane_ranks": null}],
        "recalled_at_millis": 1709620000250i64
    });
    assert_eq!(coord.send_recall_queue_job(&handle, RecallTraceJob::STREAM_ID, &payload, now), QueuedJobOutcome::Queued);
    let report = coord.write_queued_recall_traces(&handle, now).unwrap();
    assert_eq!((report.jobs_written, report.jobs_held), (0, 0));
    assert_eq!(coord.pending_recall_trace_jobs(&handle), 0);
    assert_eq!(store.count_recall_traces().unwrap(), 0);
}
