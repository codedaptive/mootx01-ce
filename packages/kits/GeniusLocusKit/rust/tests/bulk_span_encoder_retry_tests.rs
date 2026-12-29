//! The bulk lanes' own span encoder after a failed load (GENIUSLOCUSKIT_SPEC § Span encoder
//! compute units): no load attempt before the retry time, the cross encoder's doubling wait read
//! from the shared lifecycle vector, and a successful load or a close clearing it. Twins of the
//! Swift tests of the same names in camelCase.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, PlacementUnit, SpanEncoder};
use genius_locus_kit::cross_encoder_lifecycle::CrossEncoderTimings;
use genius_locus_kit::{EncoderComputeUnits, EncoderLane, EstateCoordinator, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use crate::fixed_directory_resolver::FixedDirectoryResolver;

const T0: i64 = 1_800_000_000_000;

struct MadeSpanEncoder(EncoderModelSpec);

impl SpanEncoder for MadeSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.0 }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> { Ok(spans.iter().map(|_| vec![1.0]).collect()) }
}

struct BulkLane {
    coord: EstateCoordinator,
    store: Arc<dyn DrawerStore>,
    handle: EstateHandle,
    calls: Arc<AtomicUsize>,
    fails: Arc<AtomicBool>,
}

impl BulkLane {
    fn open() -> Self {
        let mut coord = EstateCoordinator::new();
        coord.set_model_directory_resolver(Box::new(FixedDirectoryResolver(std::env::temp_dir())));
        coord.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu });
        let (calls, fails) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(true)));
        let (counted, failing) = (Arc::clone(&calls), Arc::clone(&fails));
        coord.install_span_encoder_maker(Some(Box::new(move |spec, _, _, _| {
            counted.fetch_add(1, Ordering::SeqCst);
            if failing.load(Ordering::SeqCst) {
                return Err(EncoderError::LoadFailed("scripted bulk load failure".into()));
            }
            Ok(Arc::new(MadeSpanEncoder(spec.clone())))
        })));
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(1_800_000_000, None).unwrap());
        let handle = coord.open(Arc::clone(&store), OwnerCredentials::new("bulk-span-encoder-retry"), 0, i64::MAX).unwrap();
        coord.register_span_encoder(&handle, Arc::new(MadeSpanEncoder(EncoderModelSpec::floor())));
        BulkLane { coord, store, handle, calls, fails }
    }

    fn request(&self, now_millis: i64) -> Option<Arc<dyn SpanEncoder>> {
        self.coord.span_encoder_for_lane(&self.handle, EncoderLane::Bulk, now_millis)
    }

    fn calls(&self) -> usize { self.calls.load(Ordering::SeqCst) }
}

fn vector_waits_millis() -> Vec<i64> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../SynapseKit/Tests/Fixtures/encoder/cross_encoder_lifecycle.json");
    let vector: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    vector["retry_wait_seconds_by_consecutive_failure"].as_array().unwrap().iter().map(|s| s.as_i64().unwrap() * 1000).collect()
}

#[test]
fn failed_bulk_load_is_not_retried_before_its_time() {
    let lane = BulkLane::open();
    for (row, at, calls) in [
        ("the first request loads and fails", T0, 1),
        ("1 s before the 30 s wait ends: no attempt", T0 + 29_000, 1),
        ("at the retry time: a new attempt", T0 + 30_000, 2),
    ] {
        assert!(lane.request(at).is_none(), "{row}");
        assert_eq!(lane.calls(), calls, "{row}");
    }
}

#[test]
fn bulk_retry_wait_doubles_to_the_cap() {
    let shorter = CrossEncoderTimings { retry_start_millis: 1_000, retry_cap_millis: 4_000, ..CrossEncoderTimings::default() };
    for (row, timings, waits) in [
        ("default timings: the shared vector's schedule", None, vector_waits_millis()),
        ("start 1 s, cap 4 s", Some(shorter), vec![1_000, 2_000, 4_000, 4_000]),
    ] {
        let lane = BulkLane::open();
        if let Some(timings) = timings {
            lane.coord.set_cross_encoder_timings(timings);
        }
        assert!(lane.request(T0).is_none(), "{row}");
        let mut failed_at = T0;
        for (k, wait) in waits.into_iter().enumerate() {
            let due = failed_at + wait;
            assert!(lane.request(due - 1_000).is_none(), "{row}: failure {}", k + 1);
            assert_eq!(lane.calls(), k + 1, "{row}: failure {}, 1 s early", k + 1);
            assert!(lane.request(due).is_none(), "{row}: failure {}", k + 1);
            assert_eq!(lane.calls(), k + 2, "{row}: failure {}, on time", k + 1);
            failed_at = due;
        }
    }
}

#[test]
fn bulk_load_success_clears_the_retry() {
    let lane = BulkLane::open();
    assert!(lane.request(T0).is_none());
    lane.fails.store(false, Ordering::SeqCst);
    let loaded = lane.request(T0 + 30_000).expect("the retry at its time loads");
    assert_eq!(lane.calls(), 2);
    for at in [T0 + 30_000, T0 + 31_000, T0 + 3_600_000] {
        assert!(Arc::ptr_eq(&lane.request(at).expect("held"), &loaded), "at {at}");
    }
    assert_eq!(lane.calls(), 2, "no further load");
}

#[test]
fn close_clears_the_bulk_retry() {
    let mut lane = BulkLane::open();
    assert!(lane.request(T0).is_none());
    lane.coord.close(&lane.handle).unwrap();
    let reopened = lane.coord.open(Arc::clone(&lane.store), OwnerCredentials::new("bulk-span-encoder-retry"), 0, i64::MAX).unwrap();
    assert_eq!(reopened, lane.handle, "the reopen gets the same handle");
    lane.coord.register_span_encoder(&reopened, Arc::new(MadeSpanEncoder(EncoderModelSpec::floor())));
    assert!(lane.request(T0 + 1_000).is_none());
    assert_eq!(lane.calls(), 2, "the reopened estate attempts a load before the old retry time");
}
