use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use genius_locus_kit::{
    DrainStatus, EstateCoordinator, EstateHandle, GeniusLocusKitError, SubjectProducer,
    SubjectProducerError,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000_000;

#[derive(Clone, Copy)]
enum Answer {
    Unavailable,
    Refused,
    Success,
}

struct StubProducer {
    calls: AtomicUsize,
    answer: Answer,
}

impl StubProducer {
    fn new(answer: Answer) -> Self {
        Self { calls: AtomicUsize::new(0), answer }
    }

    fn calls(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl SubjectProducer for StubProducer {
    fn pipeline_version(&self) -> &str { "stub-v1" }

    fn subject_for_content(&self, content: &str) -> Result<String, SubjectProducerError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        match self.answer {
            Answer::Unavailable => Err(SubjectProducerError::Unavailable("rate limited".into())),
            Answer::Refused => Err(SubjectProducerError::Refused("guardrail".into())),
            Answer::Success => Ok(content.lines().next().unwrap_or("").chars().take(120).collect()),
        }
    }
}

fn open_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("subject-backfill-tests"), 0, 100)
        .expect("open must succeed");
    (coord, handle)
}

fn seed_debt(coord: &EstateCoordinator, handle: &EstateHandle, count: usize) {
    for i in 1..=count {
        let frame = CaptureFrame::new(
            format!("Debt row number {i} awaiting a subject."),
            CaptureChannel::Typed,
            "backfill-tests",
            LatticeAnchor::udc("000"),
            "subject-backfill-tests",
            "test-model-v1",
        );
        coord.capture(handle, frame, NOW).expect("capture must succeed");
    }
}

/// The subject backfill lane's detail, read at `now`.
fn lane_detail(coord: &EstateCoordinator, handle: &EstateHandle, now: i64) -> String {
    coord.drain_statuses_at(handle, now).unwrap().into_iter()
        .find(|lane| lane.name == DrainStatus::SUBJECT_BACKFILL_NAME)
        .expect("subject backfill lane").detail.expect("lane detail")
}

#[test]
fn a_rate_limited_producer_waits_five_minutes_before_it_is_asked_again() {
    let (mut coord, handle) = open_estate();
    seed_debt(&coord, &handle, 2);
    let producer = Arc::new(StubProducer::new(Answer::Unavailable));
    coord.register_subject_producer(&handle, producer.clone()).unwrap();

    let error = coord.subject_backfill_sweep(&handle, 10, NOW).unwrap_err();
    assert!(matches!(error, GeniusLocusKitError::UnderlyingEstateFailure { reason }
        if reason == "subject producer: unavailable: rate limited"));
    let estate = coord.estate_for(&handle).unwrap();
    assert_eq!(estate.count_subject_debt_for_producer(&[], Some("stub-v1")).unwrap(), 2);
    assert_eq!(estate.count_subject_refused("stub-v1").unwrap(), 0);
    assert_eq!(producer.calls(), 1);

    let waiting = coord.subject_backfill_sweep(&handle, 10, NOW + 299_000);
    assert!(waiting.is_ok(), "a sweep during the wait must return a report: {waiting:?}");
    let report = waiting.unwrap();
    assert_eq!((report.written, report.refused, report.skipped_inadmissible, report.remaining_debt), (0, 0, 0, 2));
    assert_eq!(producer.calls(), 1);
    assert!(coord.subject_backfill_sweep(&handle, 10, NOW + 300_000).is_err());
    assert_eq!(producer.calls(), 2);
}

#[test]
fn the_lane_shows_the_blocked_reason_while_waiting() {
    let (mut coord, handle) = open_estate();
    seed_debt(&coord, &handle, 1);
    coord.register_subject_producer(&handle, Arc::new(StubProducer::new(Answer::Unavailable))).unwrap();
    assert!(coord.subject_backfill_sweep(&handle, 10, NOW).is_err());
    assert_eq!(lane_detail(&coord, &handle, NOW), "pipeline: stub-v1, refused: 0; blocked reason: rate limited");

    let producer = Arc::new(StubProducer::new(Answer::Success));
    coord.register_subject_producer(&handle, producer.clone()).unwrap();
    assert_eq!(lane_detail(&coord, &handle, NOW), "pipeline: stub-v1, refused: 0; blocked reason: rate limited");
    let report = coord.subject_backfill_sweep(&handle, 10, NOW + 300_000).unwrap();
    assert_eq!(report.written, 1);
    assert_eq!(producer.calls(), 1);
    assert_eq!(lane_detail(&coord, &handle, NOW + 300_000), "pipeline: stub-v1, refused: 0");
}

#[test]
fn a_sweep_past_the_wait_clears_the_blocked_reason_even_with_no_debt() {
    let (mut coord, handle) = open_estate();
    seed_debt(&coord, &handle, 1);
    let producer = Arc::new(StubProducer::new(Answer::Unavailable));
    coord.register_subject_producer(&handle, producer.clone()).unwrap();
    assert!(coord.subject_backfill_sweep(&handle, 10, NOW).is_err());

    let estate = coord.estate_for(&handle).unwrap();
    let drawer = estate.all_drawers().unwrap().pop().unwrap();
    estate.set_subject_representation(&drawer.id, "A manually supplied subject.", "manual-v1", NOW + 1).unwrap();
    let waiting = coord.subject_backfill_sweep(&handle, 10, NOW + 299_000).unwrap();
    assert_eq!(waiting.remaining_debt, 0);
    assert_eq!(lane_detail(&coord, &handle, NOW + 299_000), "pipeline: stub-v1, refused: 0; blocked reason: rate limited");

    let report = coord.subject_backfill_sweep(&handle, 10, NOW + 300_000).unwrap();
    assert_eq!((report.written, report.refused, report.skipped_inadmissible, report.remaining_debt), (0, 0, 0, 0));
    assert_eq!(producer.calls(), 1);
    assert_eq!(lane_detail(&coord, &handle, NOW + 300_000), "pipeline: stub-v1, refused: 0");
}

#[test]
fn a_refused_drawer_lowers_remaining_debt_and_is_not_asked_again() {
    let (mut coord, handle) = open_estate();
    seed_debt(&coord, &handle, 2);
    let producer = Arc::new(StubProducer::new(Answer::Refused));
    coord.register_subject_producer(&handle, producer.clone()).unwrap();
    let first = coord.subject_backfill_sweep(&handle, 1, NOW).unwrap();
    assert_eq!((first.written, first.refused, first.remaining_debt), (0, 1, 1));
    assert_eq!(producer.calls(), 1);
    let second = coord.subject_backfill_sweep(&handle, 10, NOW + 1).unwrap();
    assert_eq!((second.written, second.refused, second.remaining_debt), (0, 1, 0));
    assert_eq!(producer.calls(), 2);
    let third = coord.subject_backfill_sweep(&handle, 10, NOW + 2).unwrap();
    assert_eq!((third.written, third.refused, third.remaining_debt), (0, 0, 0));
    assert_eq!(producer.calls(), 2);
}

#[test]
fn a_wait_does_not_survive_close_and_reopen() {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(Arc::clone(&store), OwnerCredentials::new("subject-backfill-tests"), 0, 100).unwrap();
    seed_debt(&coord, &handle, 1);
    coord.register_subject_producer(&handle, Arc::new(StubProducer::new(Answer::Unavailable))).unwrap();
    assert!(coord.subject_backfill_sweep(&handle, 10, NOW).is_err());
    coord.close(&handle).unwrap();

    let reopened = coord.open(store, OwnerCredentials::new("subject-backfill-tests"), 0, 100).unwrap();
    assert_eq!(reopened, handle);
    let producer = Arc::new(StubProducer::new(Answer::Success));
    coord.register_subject_producer(&reopened, producer.clone()).unwrap();
    let report = coord.subject_backfill_sweep(&reopened, 10, NOW + 1).unwrap();
    assert_eq!((report.written, report.remaining_debt), (1, 0));
    assert_eq!(producer.calls(), 1);
    assert_eq!(lane_detail(&coord, &reopened, NOW + 1), "pipeline: stub-v1, refused: 0");
}
