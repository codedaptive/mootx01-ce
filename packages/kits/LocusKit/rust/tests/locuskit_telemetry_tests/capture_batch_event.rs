// codechi:test rit
//! `Estate::capture_batch` emits one capture event per row, and none when refused.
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
use locus_kit::error::LocusKitError;
use uuid::Uuid;

use crate::serial::global_lock;
use super::support::{CapturingSink, TelemetryReset, capture_frame_with_content, make_fresh_estate};

/// Estate::capture_batch emits exactly one StatSample::Event per stored drawer
/// when monitoring is enabled, in input order: kind=Capture, noun_type=0
/// (Drawer), row_id=that drawer's id, estate=the estate UUID.
///
/// Frame 2 carries a `capture_date` far from `now`. Its event ts is still the
/// batch `now` in epoch seconds, not the capture date: every event of a batch
/// takes ts from the same batch clock. This matches Swift `Estate.captureBatch`
/// (`now.timeIntervalSince1970`, shared by every inserted drawer).
#[test]
fn capture_batch_emits_one_capture_event_per_row() {
    const NOW: i64 = 1_700_000_000_500;
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let estate = make_fresh_estate();
    let estate_tag = estate.estate_uuid().to_string();

    let frame_1 = capture_frame_with_content("batch event content one");
    let mut frame_2 = capture_frame_with_content("batch event content two");
    frame_2.capture_date = Some(1_600_000_000);
    let frame_3 = capture_frame_with_content("batch event content three");

    let drawers = estate
        .capture_batch(vec![frame_1, frame_2, frame_3], NOW)
        .expect("Estate::capture_batch must succeed");
    assert_eq!(
        drawers.len(),
        3,
        "Estate::capture_batch must return one drawer per frame; got {}",
        drawers.len()
    );

    let events = sink.event_samples_for_estate(&estate_tag);
    assert_eq!(
        events.len(),
        3,
        "Estate::capture_batch must emit one Event per drawer for estate {}; got {}",
        estate_tag,
        events.len()
    );
    for (i, sample) in events.iter().enumerate() {
        if let StatSample::Event { kind, noun_type, row_id, estate: ev_estate, ts } = sample {
            assert_eq!(*kind, EventKind::Capture, "event {} kind must be Capture; got {:?}", i, kind);
            // Drawer NounType wire-stable value = 0 (SubstrateTypes)
            assert_eq!(*noun_type, 0i64, "event {} Drawer noun_type must be 0; got {}", i, noun_type);
            assert_eq!(
                row_id, &drawers[i].id,
                "event {} row_id must equal drawers[{}].id (input order)", i, i
            );
            assert_eq!(ev_estate, &estate_tag, "event {} estate must match the estate UUID", i);
            assert_eq!(
                *ts, 1_700_000_000.5,
                "event {} ts must be the batch now in epoch seconds, not the capture_date; got {}", i, ts
            );
        } else {
            panic!("event {} expected StatSample::Event; got {:?}", i, sample);
        }
    }
}

/// A refused Estate::capture_batch emits no Event for the estate, whichever
/// layer refuses the batch:
///   (a) validation: frame 3 has empty content, so the batch is refused
///       (InvalidContent) before any write;
///   (b) store: frame 3 names a predecessor that does not exist, so the batch
///       transaction refuses it (DrawerNotFound) and rolls back the whole batch,
///       including the two valid frames written before it.
#[test]
fn capture_batch_refused_emits_no_capture_event() {
    const NOW: i64 = 1_700_000_000;
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    let estate = make_fresh_estate();
    let estate_tag = estate.estate_uuid().to_string();

    // (a) Validation refusal.
    let result = estate.capture_batch(
        vec![
            capture_frame_with_content("refused batch content one"),
            capture_frame_with_content("refused batch content two"),
            capture_frame_with_content(""),
        ],
        NOW,
    );
    match result {
        Err(LocusKitError::InvalidContent(_)) => {}
        other => panic!("empty content must refuse with InvalidContent; got {:?}", other),
    }
    assert_eq!(
        sink.event_samples_for_estate(&estate_tag).len(),
        0,
        "a validation-refused capture_batch must emit no Event for estate {}",
        estate_tag
    );

    // (b) Store refusal: rolled back, so no Event for the valid frames either.
    let missing_id = Uuid::new_v4().to_string();
    let mut missing_predecessor = capture_frame_with_content("refused batch content six");
    missing_predecessor.prior_id = Some(missing_id.clone());
    let result = estate.capture_batch(
        vec![
            capture_frame_with_content("refused batch content four"),
            capture_frame_with_content("refused batch content five"),
            missing_predecessor,
        ],
        NOW,
    );
    match result {
        Err(LocusKitError::DrawerNotFound { id }) => assert_eq!(
            id, missing_id,
            "DrawerNotFound must name the missing predecessor"
        ),
        other => panic!("missing prior_id must refuse with DrawerNotFound; got {:?}", other),
    }
    assert_eq!(
        sink.event_samples_for_estate(&estate_tag).len(),
        0,
        "a store-refused capture_batch must emit no Event for estate {}",
        estate_tag
    );
}
