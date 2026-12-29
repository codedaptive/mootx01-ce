// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, PlacementUnit, SpanEncoder};
use genius_locus_kit::{EncoderComputeUnits, EncoderLane, EstateCoordinator, EstateHandle};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use crate::fixed_directory_resolver::FixedDirectoryResolver;

const MODEL_DIRECTORY: &str = "/models/maker-install";

struct MadeSpanEncoder(EncoderModelSpec);

impl SpanEncoder for MadeSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.0 }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> { Ok(spans.iter().map(|_| vec![1.0]).collect()) }
}

fn open(units: EncoderComputeUnits, directory: &Path) -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(1_800_000_000, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("encoder-maker-install"), 0, i64::MAX).unwrap();
    coord.provision_embedding_provider(&handle, EstateCoordinator::ENCODER_PROVIDER_ID).unwrap();
    assert!(coord.seed_default_encoder_model_if_absent(&handle).unwrap());
    coord.provision_encoder_batch(&handle, 7).unwrap();
    coord.set_encoder_compute_units(units);
    coord.set_model_directory_resolver(Box::new(FixedDirectoryResolver(directory.to_path_buf())));
    (coord, handle)
}

#[test]
fn install_span_encoder_maker() {
    let units = EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu };
    let (mut coord, handle) = open(units, Path::new(MODEL_DIRECTORY));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&calls);
    coord.install_span_encoder_maker(Some(Box::new(move |spec, unit, directory, batch| {
        log.lock().unwrap().push((spec.model_id.clone(), unit, directory.to_path_buf(), batch));
        Ok(Arc::new(MadeSpanEncoder(spec.clone())))
    })));
    coord.activate_span_encoder(&handle, false);
    coord.span_encoder_for_lane(&handle, EncoderLane::Bulk, 0).expect("the bulk lane's own encoder");
    let expected = [
        ("recall lane, activation", PlacementUnit::NeuralEngine),
        ("bulk lane on its own unit", PlacementUnit::Gpu),
    ];
    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), expected.len());
    for ((row, unit), call) in expected.iter().zip(calls.iter()) {
        assert_eq!(call, &("arctic-embed-s-w60".to_string(), *unit, PathBuf::from(MODEL_DIRECTORY), 7), "{row}");
    }
}

#[cfg(feature = "cross-encoder")]
#[test]
fn install_pair_scorer_maker() {
    use corpus_kit::encoder::{CrossEncoderProfile, PairScorer};

    struct MadePairScorer(CrossEncoderProfile);
    impl PairScorer for MadePairScorer {
        fn profile(&self) -> &CrossEncoderProfile { &self.0 }
        fn backend(&self) -> &str { "maker" }
        fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> { Ok(vec![0.0; spans.len()]) }
    }

    let units = EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu };
    let (coord, handle) = open(units, Path::new(MODEL_DIRECTORY));
    let calls = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&calls);
    coord.install_pair_scorer_maker(Some(Box::new(move |profile, unit, directory| {
        log.lock().unwrap().push((profile.model_id.clone(), unit, directory.to_path_buf()));
        Ok(Arc::new(MadePairScorer(profile.clone())))
    })));
    for (row, lane, unit) in [
        ("recall lane", EncoderLane::Recall, PlacementUnit::NeuralEngine),
        ("bulk lane on its own unit", EncoderLane::Bulk, PlacementUnit::Gpu),
    ] {
        coord.pair_scorer_for(&handle, 0, lane).expect(row);
        let last = calls.lock().unwrap().last().cloned();
        assert_eq!(last, Some(("ms-marco-minilm-l6-cross-v1".to_string(), unit, PathBuf::from(MODEL_DIRECTORY))), "{row}");
    }
    assert_eq!(calls.lock().unwrap().len(), 2);
}

#[test]
fn no_maker_installed_no_maker_call_and_lane_not_dead() {
    let directory = crate::scratch::ScratchDir::new("encoder-maker-none");
    let units = EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu };
    let (mut coord, handle) = open(units, &directory);
    let makes = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&makes);
    coord.install_span_encoder_maker(Some(Box::new(move |spec, _, _, _| {
        counted.fetch_add(1, Ordering::SeqCst);
        Ok(Arc::new(MadeSpanEncoder(spec.clone())))
    })));
    coord.install_span_encoder_maker(None);
    coord.activate_span_encoder(&handle, false);
    assert_eq!(makes.load(Ordering::SeqCst), 0, "the uninstalled maker is not called");
    assert!(
        coord.registered_span_encoder(&handle).is_none(),
        "nothing is registered, and the lane is not dead: a dead lane's registered_span_encoder returns its dead marker"
    );
}
