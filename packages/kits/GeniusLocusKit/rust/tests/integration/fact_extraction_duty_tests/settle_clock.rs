use std::sync::{Arc, atomic::{AtomicI64, Ordering}};

use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorModelSpec,
};
use genius_locus_kit::brain::duty_queue::DutyKind;
use locus_kit::drawer_store::DrawerStore;
use queuekit::{HLC, StreamId};

use super::support::{capture, open, spec, FakeExtractor, NOW, SOURCE};

struct ClockAdvancingExtractor {
    inner: FakeExtractor,
    clock: Arc<AtomicI64>,
}

impl FactExtractor for ClockAdvancingExtractor {
    fn spec(&self) -> &FactExtractorModelSpec { self.inner.spec() }

    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        if request.source_text.contains("advance the clock") {
            self.clock.store(NOW + 181_000, Ordering::SeqCst);
        }
        self.inner.extract(request)
    }
}

#[test]
fn settle_uses_clock_after_batch() {
    let (mut coordinator, handle, store) = open();
    let clock = Arc::new(AtomicI64::new(NOW));
    let mut bounded_spec = spec();
    bounded_spec.maximum_input_characters = 700;
    coordinator.activate_fact_extractor(Arc::new(ClockAdvancingExtractor {
        inner: FakeExtractor { spec: bounded_spec, empty: false, grounded: true },
        clock: Arc::clone(&clock),
    }), "settle-clock", &handle).unwrap();

    let retry_id = capture(&coordinator, &handle, &format!("{}{SOURCE}", "é😀 Background material. ".repeat(40)));
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap().chunks_processed, 1);

    // The first window leaves a real checkpoint; move its retry past the stale clock's 120-second limit.
    let checkpoints = coordinator.centroid_checkpoint_store_for_tests(&handle).unwrap();
    let stream = StreamId("fact-extraction-checkpoints".into());
    let (id, payload) = checkpoints.payloads_with_prefix(&stream, "").unwrap().into_iter()
        .find(|(_, payload)| serde_json::from_slice::<serde_json::Value>(payload).unwrap()["sourceId"] == retry_id)
        .unwrap();
    let mut state: serde_json::Value = serde_json::from_slice(&payload).unwrap();
    state["nextAttemptAt"] = 1_700_000_180.0.into();
    assert!(checkpoints.compare_and_swap(&id, &stream, Some(&payload), &serde_json::to_vec(&state).unwrap(),
        HLC { physical_time: 0, logical_count: 0, node_id: 0 }).unwrap());
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW).unwrap().retrying, 1);

    let batch_id = capture(&coordinator, &handle, "This batch will advance the clock.");
    coordinator.pay_duty_until_settled_clocked(
        &handle, DutyKind::FactExtraction, NOW, Some(&|| clock.load(Ordering::SeqCst)), |_| {},
    ).unwrap();

    assert!(store.get_drawer(&batch_id).unwrap().unwrap().are_facts_extracted());
    assert!(store.get_drawer(&retry_id).unwrap().unwrap().are_facts_extracted(),
        "the retry became due while the first batch ran");
    assert_eq!(store.all_kg_facts().unwrap().iter().filter(|fact| fact.source_drawer_id == retry_id).count(), 1);
}

#[test]
fn settle_waits_from_clock_when_no_progress() {
    let (mut coordinator, handle, store) = open();
    let mut bounded_spec = spec();
    bounded_spec.maximum_input_characters = 700;
    coordinator.activate_fact_extractor(Arc::new(FakeExtractor {
        spec: bounded_spec, empty: false, grounded: true,
    }), "settle-clock", &handle).unwrap();

    let retry_id = capture(&coordinator, &handle, &format!("{}{SOURCE}", "é😀 Background material. ".repeat(40)));
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap().chunks_processed, 1);

    let checkpoints = coordinator.centroid_checkpoint_store_for_tests(&handle).unwrap();
    let stream = StreamId("fact-extraction-checkpoints".into());
    let (id, payload) = checkpoints.payloads_with_prefix(&stream, "").unwrap().into_iter()
        .find(|(_, payload)| serde_json::from_slice::<serde_json::Value>(payload).unwrap()["sourceId"] == retry_id)
        .unwrap();
    let mut state: serde_json::Value = serde_json::from_slice(&payload).unwrap();
    state["nextAttemptAt"] = 1_700_000_180.0.into();
    assert!(checkpoints.compare_and_swap(&id, &stream, Some(&payload), &serde_json::to_vec(&state).unwrap(),
        HLC { physical_time: 0, logical_count: 0, node_id: 0 }).unwrap());
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW).unwrap().retrying, 1);

    coordinator.pay_duty_until_settled_clocked(
        &handle, DutyKind::FactExtraction, NOW, Some(&|| NOW + 181_000), |_| {},
    ).unwrap();

    assert!(store.get_drawer(&retry_id).unwrap().unwrap().are_facts_extracted());
    assert_eq!(store.all_kg_facts().unwrap().iter().filter(|fact| fact.source_drawer_id == retry_id).count(), 1);
}
