// codechi:test rit
//! `Estate::capture_tunnel` emits one capture event.
//!
//! §7 Event emission — Estate::capture / capture_tunnel / capture_batch
//!
//! These tests verify that the estate-level verb wrappers (the `estate_verbs/` module)
//! emit a StatSample::Event with kind=Capture after successfully writing
//! to the backing store. capture_batch emits one Event per drawer in the
//! batch, after the batch's single store transaction has committed. The
//! DrawerStoreCore layer emits Metric samples; the Event emission is a
//! distinct, higher-level instrumentation point.
//!
//! NounType wire-stable values (SubstrateTypes): Drawer=0, Tunnel=1.

use std::sync::Arc;

use intellectus_lib::{EventKind, Intellectus, StatSample};
use locus_kit::frames::TunnelCaptureFrame;

use crate::serial::global_lock;
use super::support::{CapturingSink, TelemetryReset, make_fresh_estate};

/// A minimal valid TunnelCaptureFrame for event-emission tests.
fn tunnel_capture_frame() -> TunnelCaptureFrame {
    TunnelCaptureFrame::new(
        "wing-a",
        "room-event-test",
        "wing-b",
        "room-event-test-b",
        "test-link",
        "test-agent",
    )
}

/// Estate::capture_tunnel emits exactly one StatSample::Event with kind=Capture,
/// noun_type=1 (Tunnel), row_id=tunnel.id, and ts equal to the caller's now
/// in epoch seconds when monitoring is enabled.
#[test]
fn capture_tunnel_emits_capture_event() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let estate = make_fresh_estate();
    let estate_tag = estate.estate_uuid().to_string();

    let tunnel = estate
        .capture_tunnel(tunnel_capture_frame(), 1_700_000_000_500)
        .expect("Estate::capture_tunnel must succeed");

    let events = sink.event_samples_for_estate(&estate_tag);
    assert_eq!(
        events.len(),
        1,
        "Estate::capture_tunnel must emit exactly one Event for estate {}; got {}",
        estate_tag,
        events.len()
    );
    if let Some(StatSample::Event { kind, noun_type, row_id, estate: ev_estate, ts }) =
        events.first()
    {
        assert_eq!(
            *kind,
            EventKind::Capture,
            "Event kind must be Capture; got {:?}",
            kind
        );
        // Tunnel NounType wire-stable value = 1 (SubstrateTypes)
        assert_eq!(*noun_type, 1i64, "Tunnel noun_type must be 1; got {}", noun_type);
        assert_eq!(
            row_id, &tunnel.id,
            "Event row_id must equal the returned tunnel id"
        );
        assert_eq!(
            ev_estate, &estate_tag,
            "Event estate must match the estate UUID"
        );
        assert_eq!(
            *ts, 1_700_000_000.5,
            "Event ts must be the caller's now in epoch seconds"
        );
    } else {
        panic!("Expected StatSample::Event; got {:?}", events.first());
    }
}
