use std::sync::{Arc, Mutex};

use genius_locus_kit::brain::duty_queue::{DutyKind, DutyLimits};
use genius_locus_kit::{EstateCoordinator, EstateHandle, SubjectProducer, SubjectProducerError};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::{subject_refused_marker, DrawerStore};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000_000;
const CONTENTS: [&str; 3] = ["First debt row.", "Second debt row.", "Third debt row."];

#[derive(Default)]
struct InadmissibleProducer {
    asked: Mutex<Vec<String>>,
}

impl SubjectProducer for InadmissibleProducer {
    fn pipeline_version(&self) -> &str { "bad-v1" }

    fn subject_for_content(&self, content: &str) -> Result<String, SubjectProducerError> {
        self.asked.lock().unwrap().push(content.to_string());
        Ok("This is a note about the row.".to_string())
    }
}

fn open_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("subject-backfill-tests"), 0, 100).unwrap();
    (coord, handle)
}

fn seed_debt(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    CONTENTS.iter().zip([NOW, NOW + 1, NOW + 2]).map(|(content, captured_at)| {
        let frame = CaptureFrame::new(
            *content, CaptureChannel::Typed, "backfill-tests", LatticeAnchor::udc("000"),
            "subject-backfill-tests", "test-model-v1",
        );
        coord.capture(handle, frame, captured_at).unwrap().id
    }).collect()
}

#[test]
fn inadmissible_answer_settles_and_the_next_sweep_asks_the_third() {
    let (mut coord, handle) = open_estate();
    let ids = seed_debt(&coord, &handle);
    let producer = Arc::new(InadmissibleProducer::default());
    coord.register_subject_producer(&handle, producer.clone()).unwrap();

    let first = coord.subject_backfill_sweep(&handle, 2, NOW + 10).unwrap();
    assert_eq!(*producer.asked.lock().unwrap(), [CONTENTS[0], CONTENTS[1]]);
    assert_eq!((first.written, first.refused, first.skipped_inadmissible, first.remaining_debt), (0, 2, 0, 1));
    let drawers = coord.estate_for(&handle).unwrap().all_drawers().unwrap();
    for id in &ids[..2] {
        let drawer = drawers.iter().find(|drawer| &drawer.id == id).unwrap();
        assert_eq!(drawer.subject_pipeline_version.as_deref(), Some(subject_refused_marker("bad-v1").as_str()));
        assert!(drawer.subject.is_none());
        let trail = coord.audit_trail(&handle, id).unwrap();
        let event = trail.last().unwrap();
        assert_eq!(event.verb, "subjectRefused");
        assert_eq!(event.reason.as_deref(), Some("inadmissible: narrativeFrame(\"this is a \")"));
    }

    producer.asked.lock().unwrap().clear();
    let second = coord.subject_backfill_sweep(&handle, 2, NOW + 20).unwrap();
    assert_eq!(*producer.asked.lock().unwrap(), [CONTENTS[2]]);
    assert_eq!((second.refused, second.remaining_debt), (1, 0));
}

#[test]
fn drain_report_counts_subject_refusals_and_skips() {
    let (mut coord, handle) = open_estate();
    seed_debt(&coord, &handle);
    coord.register_subject_producer(&handle, Arc::new(InadmissibleProducer::default())).unwrap();
    coord.configure_duty_limits(&handle, DutyLimits { subject_backfill_batch: 2, ..Default::default() });
    assert!(coord.enqueue_duty(&handle, DutyKind::SubjectBackfill, NOW + 10).unwrap());

    let report = coord.drain_duty(&handle, DutyKind::SubjectBackfill, NOW + 10).unwrap();
    assert_eq!(report.refused, 2);
    assert_eq!(report.skipped_inadmissible, 0);
    assert_eq!(report.units_paid, 0);
    assert!(report.jobs_run >= 1);
    assert_eq!(report.remaining_debt, 1);
}
