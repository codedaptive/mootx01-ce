use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{GeniusLocusKitError, SubjectProducer, SubjectProducerError};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use crate::duty_stream_support::{drop_stored_table, open, NOW};

struct DutySubjectProducer;

impl SubjectProducer for DutySubjectProducer {
    fn pipeline_version(&self) -> &str { "duty-test" }
    fn subject_for_content(&self, _: &str) -> Result<String, SubjectProducerError> {
        Ok("Test subject".into())
    }
}

#[test]
fn drain_duty_wraps_facts_backfill_batch_failure() {
    let scratch = crate::scratch::ScratchDir::new("duty-facts-batch-failure");
    let (mut coord, handle, storage) = open(&scratch.file("estate.sqlite"));
    assert_eq!(coord.enqueue_duty(&handle, DutyKind::FactsBackfill, NOW), Ok(true));
    drop_stored_table("drawers", storage.as_ref());
    assert_eq!(coord.drain_duty(&handle, DutyKind::FactsBackfill, NOW),
        Err(GeniusLocusKitError::UnderlyingEstateFailure {
            reason: "duty facts-backfill: underlying LocusKit.Estate failure: backfill_ssc_facts: active_drawers_after failed: DatabaseUnavailable: backend error: no such table: drawers".into(),
        }));
}

#[test]
fn drain_duty_passes_through_batch_failure() {
    let cases = [
        ("subject backfill", DutyKind::SubjectBackfill, "drawers", 1,
            "DatabaseUnavailable: backend error: no such table: drawers"),
        ("anomaly sweep", DutyKind::AnomalySweep, "drawers", 1,
            "DatabaseUnavailable: backend error: no such table: drawers"),
        ("chest rebin", DutyKind::ChestRebin, "container_fingerprints", 500,
            "DatabaseUnavailable: backend error: no such table: container_fingerprints"),
    ];
    let mut failed = Vec::new();
    for (name, kind, table, count, reason) in cases {
        if std::panic::catch_unwind(|| {
            let scratch = crate::scratch::ScratchDir::new("duty-passthrough-batch-failure");
            let (mut coord, handle, storage) = open(&scratch.file("estate.sqlite"));
            let frames = (0..count).map(|index| CaptureFrame::new(
                format!("Duty failure fixture {index}"), CaptureChannel::Typed, "duty-failure",
                LatticeAnchor::udc("000"), "test", "test-v1",
            )).collect();
            coord.estate_for(&handle).unwrap().capture_batch(frames, NOW - 10_000).unwrap();
            if kind == DutyKind::SubjectBackfill {
                coord.register_subject_producer(&handle, Arc::new(DutySubjectProducer)).unwrap();
            }
            assert_eq!(coord.enqueue_duty(&handle, kind, NOW), Ok(true), "{name}: enqueue");
            drop_stored_table(table, storage.as_ref());
            assert_eq!(coord.drain_duty(&handle, kind, NOW),
                Err(GeniusLocusKitError::UnderlyingEstateFailure { reason: reason.into() }), "{name}: drain");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
