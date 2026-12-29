use crate::drawer_operational::CaptureChannel;
use crate::drawer_store_inmemory::InMemoryDrawerStore;
use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::estate_types::{LatticeAnchor, OwnerCredentials};
use crate::frames::{CaptureFrame, TunnelCaptureFrame};
use crate::tunnel_operational::{TunnelKind, TunnelLifecycle, TunnelOriginClass};
use std::sync::Arc;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;

pub(super) fn make_estate_with_store() -> (Estate, Arc<InMemoryDrawerStore>) {
    // InMemoryDrawerStore::new allocates InMemoryStorage internally —
    // backend identity is visible at the type, not the argument.
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();
    (estate, store)
}

pub(super) fn sample_frame() -> TunnelCaptureFrame {
    TunnelCaptureFrame::new("wing_a", "room_1", "wing_b", "room_2", "links", "bilby")
}

pub(super) fn drawer_frame(content: &str, lineage: Uuid) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("004"),
        "test-agent",
        "minilm-v6",
    );
    f.lineage_id = Some(lineage);
    f
}

pub(super) fn assert_invalid(frame: TunnelCaptureFrame) {
    let (estate, _store) = make_estate_with_store();
    let err = estate.capture_tunnel(frame, NOW).unwrap_err();
    assert!(matches!(err, LocusKitError::InvalidContent(_)));
}

pub(super) fn drawer_frame_with_flags(content: &str, feature_flags: i64) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "test-room",
        LatticeAnchor::udc("004"),
        "test-agent",
        "minilm-v6",
    );
    f.feature_flags = feature_flags;
    f
}

pub(super) fn proposed_frame() -> TunnelCaptureFrame {
    let mut f = TunnelCaptureFrame::new(
        "wing_a", "room_1", "wing_b", "room_2",
        "hunter: negation cue 0.91", "dreaming-hunter",
    );
    f.kind = TunnelKind::Contradicts;
    f.origin_class = TunnelOriginClass::Derived;
    f.lifecycle = TunnelLifecycle::Proposed;
    f
}
