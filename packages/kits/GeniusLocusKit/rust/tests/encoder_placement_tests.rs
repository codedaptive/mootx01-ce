// codechi:test rit
//! `encoder_placements`: where each encoder of an estate runs, per lane, and
//! the serve-start stderr line built from it; the bulk lane's own encoder
//! when an operator sets another `encoder.bulk_compute_unit`. Twins of Swift
//! `EncoderActivationPlacementTests.placementsRead` and
//! `EncoderComputeUnitsTests`.

use std::sync::{Arc, Mutex};

use corpus_kit::encoder::{
    ComputePlacement, CrossEncoderProfile, EncoderError, EncoderModelSpec, PairScorer, PlacementUnit, Pooling, SpanEncoder,
};
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::{
    EncoderComputeUnits, EncoderLane, EncoderPlacementKind, EncoderPlacementReport, EncoderPlacementUnit, EstateCoordinator,
};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use crate::fixed_directory_resolver::FixedDirectoryResolver;

const MODEL_ID: &str = "arctic-placement-test";

fn spec() -> EncoderModelSpec {
    EncoderModelSpec { model_id: MODEL_ID.into(), model_version: "1.0".into(),
        dim: 2, query_prefix: String::new(), doc_prefix: String::new(), pooling: Pooling::Mean,
        tokenizer_hash: "placement".into(), window_words: 60, overlap_divisor: 2,
        max_spans: 8, max_sequence: 512 }
}

/// A span encoder that is only registered and reported, never asked to
/// encode; it reports `placement`.
struct ReportedSpanEncoder(EncoderModelSpec, Option<ComputePlacement>);

impl SpanEncoder for ReportedSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.0 }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0, 0.0]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0, 0.0]).collect())
    }
    fn compute_placement(&self) -> Option<ComputePlacement> { self.1.clone() }
}

/// A pair scorer that is only registered and reported, never asked to score.
struct ReportedPairScorer(CrossEncoderProfile);

impl PairScorer for ReportedPairScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.0 }
    fn backend(&self) -> &str { "test-double" }
    fn score(&self, _query: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> { Ok(vec![0.0; spans.len()]) }
}

fn open() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    coordinator.set_model_directory_resolver(Box::new(FixedDirectoryResolver(std::env::temp_dir())));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(1_800_000_000, None).unwrap());
    let handle = coordinator.open(store, OwnerCredentials::new("encoder-placement-tests"), 0, 100).unwrap();
    (coordinator, handle)
}

#[test]
fn encoder_placements_report_each_seam_and_lane_and_the_serve_line_prints_them() {
    use EncoderLane::{Bulk, Recall};
    use EncoderPlacementKind::{Cross, Span};
    let (mut coordinator, handle) = open();
    let engine = PlacementUnit::NeuralEngine;
    let packaged = CrossEncoderProfile::minilm_l6().model_id;
    // A bare estate: no span encoder and no check has run on the cross
    // encoder; both its lanes read not-loaded with no reason when this build
    // can load one and are absent otherwise.
    let expected_bare = if cfg!(feature = "cross-encoder") {
        vec![EncoderPlacementReport::not_loaded(Cross, Recall, packaged.clone(), engine, None),
             EncoderPlacementReport::not_loaded(Cross, Bulk, packaged.clone(), engine, None)]
    } else { Vec::new() };
    assert_eq!(coordinator.encoder_placements(&handle), expected_bare);

    coordinator.register_span_encoder(&handle, Arc::new(ReportedSpanEncoder(spec(), None)));
    coordinator.register_pair_scorer(&handle, Arc::new(ReportedPairScorer(CrossEncoderProfile::minilm_l6())));
    // Both lanes on the engine by default: the bulk lane shares each encoder and reports its placement.
    let report = |kind, lane, model: &str| EncoderPlacementReport {
        kind, lane, model_id: model.into(), requested_unit: engine, unit: EncoderPlacementUnit::Cpu, fallback_reason: None, provider: None,
    };
    let (span, cross) = (report(Span, Recall, MODEL_ID), report(Cross, Recall, &packaged));
    assert_eq!(coordinator.encoder_placements(&handle),
        vec![span.clone(), report(Span, Bulk, MODEL_ID), cross.clone(), report(Cross, Bulk, &packaged)]);

    let uuid = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    assert_eq!(span.serve_line(&handle.estate_uuid),
        format!("mootx01 encoder: estate {uuid} {MODEL_ID} span recall on cpu (requested neural-engine)"));
    assert_eq!(cross.serve_line(&handle.estate_uuid),
        format!("mootx01 encoder: estate {uuid} {packaged} cross recall on cpu (requested neural-engine)"));
    let fallback = EncoderPlacementReport::not_loaded(Cross, Recall, packaged.clone(), engine, Some("model_unavailable".into()));
    assert_eq!(fallback.serve_line(&handle.estate_uuid),
        format!("mootx01 encoder: estate {uuid} {packaged} cross recall on not-loaded (requested neural-engine) (fallback: model_unavailable)"));
}

/// Swift twin: `EncoderComputeUnitsTests` "matching units share one encoder".
#[test]
fn matching_units_share_one_encoder() {
    let (mut coordinator, handle) = open();
    let built = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&built);
    coordinator.install_span_encoder_maker(Some(Box::new(move |spec, unit, _, _| {
        log.lock().unwrap().push(unit);
        Ok(Arc::new(ReportedSpanEncoder(spec.clone(), Some(ComputePlacement::on(unit, "test")))))
    })));
    coordinator.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::Gpu, bulk: PlacementUnit::Gpu });
    let recall: Arc<dyn SpanEncoder> = Arc::new(ReportedSpanEncoder(spec(), None));
    coordinator.register_span_encoder(&handle, Arc::clone(&recall));
    let bulk = coordinator.span_encoder_for_lane(&handle, EncoderLane::Bulk, 1_800_000_000).unwrap();
    assert!(Arc::ptr_eq(&bulk, &recall));
    assert!(built.lock().unwrap().is_empty());
}

/// Swift twin: "a different bulk unit gets a distinct encoder on that unit,
/// once, held when the span-encode queue drains".
#[test]
fn a_different_bulk_unit_gets_its_own_encoder_held_when_the_queue_drains() {
    let (mut coordinator, handle) = open();
    let built = Arc::new(Mutex::new(Vec::new()));
    let log = Arc::clone(&built);
    coordinator.install_span_encoder_maker(Some(Box::new(move |spec, unit, _, _| {
        log.lock().unwrap().push(unit);
        Ok(Arc::new(ReportedSpanEncoder(spec.clone(), Some(ComputePlacement::on(unit, "test")))))
    })));
    coordinator.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu });
    let recall: Arc<dyn SpanEncoder> = Arc::new(ReportedSpanEncoder(spec(), Some(ComputePlacement::on(PlacementUnit::NeuralEngine, "test"))));
    coordinator.register_span_encoder(&handle, Arc::clone(&recall));
    assert!(Arc::ptr_eq(&coordinator.span_encoder_for_lane(&handle, EncoderLane::Recall, 1_800_000_000).unwrap(), &recall));
    let first = coordinator.span_encoder_for_lane(&handle, EncoderLane::Bulk, 1_800_000_000).unwrap();
    let again = coordinator.span_encoder_for_lane(&handle, EncoderLane::Bulk, 1_800_000_000).unwrap();
    assert!(!Arc::ptr_eq(&first, &recall));
    assert!(Arc::ptr_eq(&first, &again), "one bulk program, built once");
    assert_eq!(*built.lock().unwrap(), vec![PlacementUnit::Gpu]);

    let report = coordinator.drain_duty(&handle, DutyKind::SpanEncode, 1_800_000_000).unwrap();
    assert_eq!(report.remaining_debt, 0);
    let bulk = coordinator.encoder_placements(&handle).into_iter()
        .find(|r| r.kind == EncoderPlacementKind::Span && r.lane == EncoderLane::Bulk).unwrap();
    assert_eq!(bulk, EncoderPlacementReport {
        kind: EncoderPlacementKind::Span, lane: EncoderLane::Bulk, model_id: MODEL_ID.into(), requested_unit: PlacementUnit::Gpu,
        unit: EncoderPlacementUnit::Gpu, fallback_reason: None, provider: Some("test".into()),
    });
    let held = coordinator.span_encoder_for_lane(&handle, EncoderLane::Bulk, 1_800_000_000).unwrap();
    assert!(Arc::ptr_eq(&held, &first), "the drained queue keeps the bulk encoder");
    assert_eq!(*built.lock().unwrap(), vec![PlacementUnit::Gpu]);
}

/// Swift twin: "the status reports each lane's requested unit and the unit it
/// runs on after a forced fallback".
#[test]
fn the_status_carries_the_effective_unit_after_a_forced_fallback() {
    let (mut coordinator, handle) = open();
    coordinator.install_span_encoder_maker(Some(Box::new(|spec, _, _, _| {
        Ok(Arc::new(ReportedSpanEncoder(spec.clone(), Some(ComputePlacement::fallback(PlacementUnit::Cpu, "cpu", "no GPU")))))
    })));
    coordinator.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu });
    coordinator.register_span_encoder(&handle, Arc::new(ReportedSpanEncoder(spec(), Some(ComputePlacement::on(PlacementUnit::NeuralEngine, "test")))));
    coordinator.span_encoder_for_lane(&handle, EncoderLane::Bulk, 1_800_000_000).unwrap();
    let span: Vec<_> = coordinator.encoder_placements(&handle).into_iter().filter(|r| r.kind == EncoderPlacementKind::Span).collect();
    let bulk = EncoderPlacementReport {
        kind: EncoderPlacementKind::Span, lane: EncoderLane::Bulk, model_id: MODEL_ID.into(), requested_unit: PlacementUnit::Gpu,
        unit: EncoderPlacementUnit::Cpu, fallback_reason: Some("no GPU".into()), provider: Some("cpu".into()),
    };
    assert_eq!(span, vec![
        EncoderPlacementReport {
            kind: EncoderPlacementKind::Span, lane: EncoderLane::Recall, model_id: MODEL_ID.into(),
            requested_unit: PlacementUnit::NeuralEngine, unit: EncoderPlacementUnit::NeuralEngine, fallback_reason: None,
            provider: Some("test".into()),
        },
        bulk.clone(),
    ]);
    let uuid = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    assert_eq!(bulk.serve_line(&handle.estate_uuid),
        format!("mootx01 encoder: estate {uuid} {MODEL_ID} span bulk on cpu/cpu (requested gpu) (fallback: no GPU)"));
}

/// Swift twin: `CrossEncoderStageDirectorTests` (`+ScorerLifecycle`) "the bulk lane shares the recall
/// scorer while the units match and gets its own when they differ".
#[cfg(feature = "cross-encoder")]
#[test]
fn the_bulk_lane_shares_the_recall_scorer_while_the_units_match() {
    let (mut coordinator, handle) = open();
    let built = Arc::new(Mutex::new(0usize));
    let count = Arc::clone(&built);
    coordinator.install_pair_scorer_maker(Some(Box::new(move |profile, _, _| {
        *count.lock().unwrap() += 1;
        Ok(Arc::new(ReportedPairScorer(profile.clone())))
    })));
    let recall = coordinator.pair_scorer_for(&handle, 0, EncoderLane::Recall).unwrap().0;
    let shared = coordinator.pair_scorer_for(&handle, 0, EncoderLane::Bulk).unwrap().0;
    assert!(Arc::ptr_eq(&recall, &shared), "matching units: one scorer");
    coordinator.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu });
    let (bulk, cold) = coordinator.pair_scorer_for(&handle, 0, EncoderLane::Bulk).unwrap();
    assert!(cold && !Arc::ptr_eq(&bulk, &recall));
    assert!(Arc::ptr_eq(&coordinator.pair_scorer_for(&handle, 0, EncoderLane::Bulk).unwrap().0, &bulk), "built once");
    assert!(Arc::ptr_eq(&coordinator.pair_scorer_for(&handle, 0, EncoderLane::Recall).unwrap().0, &recall));
    assert_eq!(*built.lock().unwrap(), 2);
}

/// The bulk encoder is held after the fact-vector pass ends: same placement,
/// same encoder, one build. Swift twin: the same check after
/// `encodeOwedFactVectors`.
#[test]
fn the_fact_vector_pass_holds_the_bulk_encoder_after_it_ends() {
    let (mut coordinator, handle) = open();
    let built = Arc::new(Mutex::new(0usize));
    let count = Arc::clone(&built);
    coordinator.install_span_encoder_maker(Some(Box::new(move |spec, unit, _, _| {
        *count.lock().unwrap() += 1;
        Ok(Arc::new(ReportedSpanEncoder(spec.clone(), Some(ComputePlacement::on(unit, "test")))))
    })));
    coordinator.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu });
    coordinator.register_span_encoder(&handle, Arc::new(ReportedSpanEncoder(spec(), Some(ComputePlacement::on(PlacementUnit::NeuralEngine, "test")))));
    let bulk_unit = |coordinator: &EstateCoordinator| coordinator.encoder_placements(&handle).into_iter()
        .find(|r| r.kind == EncoderPlacementKind::Span && r.lane == EncoderLane::Bulk).unwrap().unit;
    let first = coordinator.span_encoder_for_lane(&handle, EncoderLane::Bulk, 1_800_000_000).unwrap();
    assert_eq!(bulk_unit(&coordinator), EncoderPlacementUnit::Gpu);
    coordinator.encode_owed_fact_vectors(&handle, 1_800_000_000).unwrap();
    assert_eq!(bulk_unit(&coordinator), EncoderPlacementUnit::Gpu, "the ended pass keeps it");
    let held = coordinator.span_encoder_for_lane(&handle, EncoderLane::Bulk, 1_800_000_000).unwrap();
    assert!(Arc::ptr_eq(&held, &first));
    assert_eq!(*built.lock().unwrap(), 1);
}

/// The span-encode drain detail names the bulk lane's unit, or that the bulk
/// encoder is not loaded. Swift twin: `drainStatusNamesTheBulkUnit`.
#[test]
fn the_span_encode_drain_names_the_bulk_lanes_unit() {
    use genius_locus_kit::coordinator::DrainStatus;
    let (mut coordinator, handle) = open();
    coordinator.install_span_encoder_maker(Some(Box::new(|spec, unit, _, _| {
        Ok(Arc::new(ReportedSpanEncoder(spec.clone(), Some(ComputePlacement::on(unit, "test")))))
    })));
    coordinator.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Gpu });
    coordinator.register_span_encoder(&handle, Arc::new(ReportedSpanEncoder(spec(), Some(ComputePlacement::on(PlacementUnit::NeuralEngine, "test")))));
    let detail = |coordinator: &EstateCoordinator| coordinator.drain_statuses_at(&handle, 1_800_000_000).unwrap().into_iter()
        .find(|s| s.name == DrainStatus::SPAN_ENCODE_NAME).and_then(|s| s.detail);
    assert_eq!(detail(&coordinator), Some(format!("model: {MODEL_ID} on gpu (bulk lane, not loaded)")));
    coordinator.span_encoder_for_lane(&handle, EncoderLane::Bulk, 1_800_000_000).unwrap();
    assert_eq!(detail(&coordinator), Some(format!("model: {MODEL_ID} on gpu")));
}
