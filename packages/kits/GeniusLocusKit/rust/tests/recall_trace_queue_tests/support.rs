use std::sync::Arc;
use genius_locus_kit::{EstateCoordinator, handle::EstateHandle};
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

pub(super) const NOW: i64 = 1_709_620_000_250;
pub(super) const BEFORE: &str = "2024-03-05T06:26:40.000Z";
pub(super) const AFTER: &str = "2024-03-05T06:26:41.000Z";

pub(super) fn fixture() -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(store.clone(), OwnerCredentials::new("trace-test"), 0, 100).unwrap();
    coord.capture(&handle, CaptureFrame::new("trace drawer", CaptureChannel::Typed,
        "test room", LatticeAnchor::udc("0"), "trace-test", "test-v1"), NOW).unwrap();
    (coord, handle, store)
}

pub(super) fn request(origin: RecallOrigin) -> GLKRecallRequest {
    let mut request = GLKRecallRequest::new(RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly, GLKRecallScoring::Raw, 1,
        RecallFallbackPolicy::FailClosed, origin);
    request.door = Some("test-door".into());
    request.composition = Some("test-composition".into());
    request
}

pub(super) fn queue(coord: &EstateCoordinator, handle: &EstateHandle, count: usize) {
    for _ in 0..count {
        let result = coord.recall_scored(handle, request(RecallOrigin::External), NOW).unwrap();
        assert_eq!(result.hits.len(), 1);
    }
}
