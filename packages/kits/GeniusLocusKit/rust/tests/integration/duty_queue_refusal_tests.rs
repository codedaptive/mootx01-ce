use std::sync::Arc;

use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{GeniusLocusKitError, SubjectProducer, SubjectProducerError};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;
use persistence_kit::{EstateConfiguration, SqliteStorage};
use queuekit::QueueBackend;
use substrate_types::hlc::HLCGenerator;

use crate::duty_stream_support::{drop_stored_table, open, queue, NOW};

#[test]
fn enqueue_duty_refused_stamp_throws_counter_exhausted() {
    let cases = [
        ("exhausted", i32::MAX, Err(GeniusLocusKitError::CounterExhausted), 0, true),
        ("one stamp left", i32::MAX - 1, Ok(true), 1, false),
    ];
    let mut failed = Vec::new();
    for (name, logical, expected, pending, retry) in cases {
        if std::panic::catch_unwind(|| {
            let scratch = crate::scratch::ScratchDir::new("duty-refusal");
            let (coord, handle, storage) = open(&scratch.file("estate.sqlite"));
            let kind = DutyKind::FactsBackfill;
            coord.set_dreaming_hlc_for_testing(&handle, HLCGenerator::with_state(1, i64::MAX, logical));
            assert_eq!(coord.enqueue_duty(&handle, kind, NOW), expected, "{name}: enqueue");
            let (q, _) = queue(storage.as_ref());
            assert_eq!(q.pending_count_for_stream(&kind.stream_id()).unwrap(), pending, "{name}: pending");
            if retry {
                assert_eq!(coord.enqueue_duty(&handle, kind, NOW), Err(GeniusLocusKitError::CounterExhausted), "{name}: refused again");
                assert_eq!(q.pending_count_for_stream(&kind.stream_id()).unwrap(), 0, "{name}: pending after refusal");
                coord.set_dreaming_hlc_for_testing(&handle, HLCGenerator::new(1));
                assert_eq!(coord.enqueue_duty(&handle, kind, NOW), Ok(true), "{name}: retry");
                assert_eq!(q.pending_count_for_stream(&kind.stream_id()).unwrap(), 1, "{name}: pending after retry");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

/// A paid batch survives a failed Done reply.
#[test]
fn drain_duty_pays_batch_when_done_reply_fails() {
    struct QueueDroppingProducer(EstateConfiguration);
    impl SubjectProducer for QueueDroppingProducer {
        fn pipeline_version(&self) -> &str { "duty-test" }
        fn subject_for_content(&self, _: &str) -> Result<String, SubjectProducerError> {
            let storage = SqliteStorage::new(self.0.clone()).expect("open queue SQLite");
            drop_stored_table("queuekit_jobs", &storage);
            Ok("Test subject".into())
        }
    }

    let scratch = crate::scratch::ScratchDir::new("duty-done-reply-failure");
    let (mut coord, handle, storage) = open(&scratch.file("estate.sqlite"));
    let config = storage.configuration().queue_sibling("queue.sqlite").unwrap();
    coord.capture(&handle, CaptureFrame::new(
        "Duty reply fixture", CaptureChannel::Typed, "duty-failure",
        LatticeAnchor::udc("000"), "test", "test-v1",
    ), NOW - 10_000).expect("capture");
    coord.register_subject_producer(&handle, Arc::new(QueueDroppingProducer(config))).unwrap();
    assert_eq!(coord.enqueue_duty(&handle, DutyKind::SubjectBackfill, NOW), Ok(true));

    let report = coord.drain_duty(&handle, DutyKind::SubjectBackfill, NOW)
        .expect("committed batch must survive a failed Done reply");
    assert_eq!(report.jobs_run, 1);
    assert_eq!(report.units_paid, 1);
    assert_eq!(report.remaining_debt, 0);
}
