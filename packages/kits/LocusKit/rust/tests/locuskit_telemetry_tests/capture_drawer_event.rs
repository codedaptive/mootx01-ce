// codechi:test rit
//! `Estate::capture` emits one capture event and epoch-seconds metrics.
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
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use crate::serial::global_lock;
use super::support::{CapturingSink, TelemetryReset, make_fresh_estate};

/// A minimal valid CaptureFrame for event-emission tests.
fn capture_frame() -> CaptureFrame {
    CaptureFrame::new(
        "event-emission test content",
        CaptureChannel::Typed,
        "room-event-test",
        LatticeAnchor::udc("004"),
        "test-agent",
        "minilm-v2",
    )
}

/// Estate::capture emits exactly one StatSample::Event with kind=Capture,
/// noun_type=0 (Drawer), row_id=drawer.id, and ts equal to the caller's now
/// in epoch seconds when monitoring is enabled.
#[test]
fn capture_drawer_emits_capture_event() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let estate = make_fresh_estate();
    let estate_tag = estate.estate_uuid().to_string();

    let drawer = estate
        .capture(capture_frame(), 1_700_000_000_500)
        .expect("Estate::capture must succeed");

    let events = sink.event_samples_for_estate(&estate_tag);
    assert_eq!(
        events.len(),
        1,
        "Estate::capture must emit exactly one Event for estate {}; got {}",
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
        // Drawer NounType wire-stable value = 0 (SubstrateTypes)
        assert_eq!(*noun_type, 0i64, "Drawer noun_type must be 0; got {}", noun_type);
        assert_eq!(
            row_id, &drawer.id,
            "Event row_id must equal the returned drawer id"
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

/// Estate::capture reaches add_drawer_with_metadata, whose capture latency and
/// count metrics carry the caller's now in epoch seconds, including milliseconds.
#[test]
fn capture_drawer_emits_metrics_with_epoch_seconds_timestamp() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let estate = make_fresh_estate();
    let estate_tag = estate.estate_uuid().to_string();
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    estate
        .capture(capture_frame(), 1_700_000_000_500)
        .expect("Estate::capture must succeed");

    for name in [
        "locuskit.drawer.capture_latency_ms",
        "locuskit.drawer.capture_count",
    ] {
        let metrics = sink.samples_for_estate(name, &estate_tag);
        assert_eq!(
            metrics.len(), 1,
            "Estate::capture must emit exactly one {} metric for estate {}",
            name, estate_tag
        );
        if let Some(StatSample::Metric { ts, .. }) = metrics.first() {
            assert_eq!(
                *ts, 1_700_000_000.5,
                "{} ts must be the caller's now in epoch seconds", name
            );
        } else {
            panic!("Expected StatSample::Metric; got {:?}", metrics.first());
        }
    }
}
