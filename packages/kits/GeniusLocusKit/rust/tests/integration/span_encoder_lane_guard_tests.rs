//! Twins of Swift `SpanEncoderLaneIntegrationGuardTests`: a lane-fatal
//! encoder error stops the fact pass and the drawer duty with the debt left
//! owed, and an encoder supplied to the span-encode cycle is watched for the
//! estate's lane (GENIUSLOCUSKIT_SPEC § Span encoder activation, "Dead lane").

use std::sync::atomic::Ordering;
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, EncoderModelSpec, PlacementUnit};
use genius_locus_kit::fact_vectors::FactVectorBatchResult;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::{EncoderComputeUnits, EstateCoordinator};

use crate::span_encoder_lane_guard_support::{capture_drawers, fact_debt, file_facts, span_debt, FatalFallbackEncoder};
use crate::span_encoder_lane_support::{lane_detail, EstateStores, ScriptedSpanEncoder, ENCODER_LANES, NOW};

const NO_FACTS_PAID: FactVectorBatchResult = FactVectorBatchResult { encoded: 0, reclaimed: 0, failed: 0, gave_way: false };

fn open_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let handle = EstateStores::new().open(&mut coord);
    (coord, handle)
}

fn on_the_gpu(coord: &mut EstateCoordinator) {
    coord.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::Gpu, bulk: PlacementUnit::Gpu });
}

#[test]
fn fatal_fact_batch_attempts_no_facts() {
    let (coord, handle) = open_estate();
    file_facts(&coord, &handle, 3);
    let store = coord.vector_store_for(&handle).expect("vector store");
    let encoder = ScriptedSpanEncoder::failing(EncoderError::ModelDead("broken".into()));

    let result = coord.run_fact_vector_batch(&handle, Some(&encoder), &store, 8, NOW).expect("fact batch");

    assert_eq!(result, NO_FACTS_PAID);
    assert_eq!(encoder.calls().load(Ordering::SeqCst), 1);
    assert_eq!(fact_debt(&coord, &handle), 3);
}

#[test]
fn fatal_fact_fallback_stops_before_next_fact() {
    let (coord, handle) = open_estate();
    file_facts(&coord, &handle, 3);
    let store = coord.vector_store_for(&handle).expect("vector store");
    let encoder = FatalFallbackEncoder::new();

    let result = coord.run_fact_vector_batch(&handle, Some(&encoder), &store, 8, NOW).expect("fact batch");

    assert_eq!(result, NO_FACTS_PAID);
    assert_eq!(encoder.calls().load(Ordering::SeqCst), 2);
    assert_eq!(fact_debt(&coord, &handle), 3);
}

#[test]
fn owed_facts_stop_after_fatal_batch() {
    let (mut coord, handle) = open_estate();
    file_facts(&coord, &handle, 3);
    assert_eq!(fact_debt(&coord, &handle), 3);
    let encoder = ScriptedSpanEncoder::failing(EncoderError::ModelDead("broken".into()));
    let calls = encoder.calls();
    coord.register_span_encoder(&handle, Arc::new(encoder));
    on_the_gpu(&mut coord);
    coord.provision_encoder_batch(&handle, 2).expect("encoder_batch");

    assert_eq!(coord.encode_owed_fact_vectors(&handle, NOW).expect("fact pass"), 0);

    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(fact_debt(&coord, &handle), 3);
}

#[test]
fn deferred_facts_stop_after_fatal_batch() {
    let (mut coord, handle) = open_estate();
    coord.begin_deferred_fact_vectors(&handle).unwrap();
    file_facts(&coord, &handle, 3);
    let encoder = ScriptedSpanEncoder::failing(EncoderError::ModelDead("broken".into()));
    let calls = encoder.calls();
    coord.register_span_encoder(&handle, Arc::new(encoder));
    coord.provision_encoder_batch(&handle, 2).expect("encoder_batch");

    assert_eq!(coord.end_deferred_fact_vectors(&handle, NOW).expect("deferral end"), 0);

    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(fact_debt(&coord, &handle), 3);
}

#[test]
fn drawer_duty_stops_after_fatal_fallback_and_keeps_debt() {
    let (mut coord, handle) = open_estate();
    capture_drawers(&coord, &handle, 3);
    let owed = span_debt(&coord, &handle);
    assert!(owed >= 3, "{owed}");
    let encoder = FatalFallbackEncoder::new();
    let calls = encoder.calls();
    coord.register_span_encoder(&handle, Arc::new(encoder));
    on_the_gpu(&mut coord);
    coord.provision_encoder_batch(&handle, 8).expect("encoder_batch");

    assert_eq!(coord.run_span_encode_batch(&handle, NOW).expect("duty batch"), 0);

    assert_eq!(calls.load(Ordering::SeqCst), 2);
    assert_eq!(span_debt(&coord, &handle), owed);
}

#[test]
fn supplied_encoder_fatal_error_turns_lane_off() {
    let (coord, handle) = open_estate();
    capture_drawers(&coord, &handle, 1);
    let store = coord.vector_store_for(&handle).expect("vector store");
    let encoder = ScriptedSpanEncoder::failing(EncoderError::DeadlineExceeded("late".into()));

    coord.run_span_encode_batch_with(&handle, Some(&encoder), &store, 8, NOW).expect("duty batch");

    assert_eq!(encoder.calls().load(Ordering::SeqCst), 1);
    assert_eq!(
        lane_detail(&coord, &handle, ENCODER_LANES[0]).as_deref(),
        Some("encoder off: encode deadline exceeded (late)")
    );
}

#[test]
fn supplied_encoder_is_not_called_when_lane_is_dead() {
    let (coord, handle) = open_estate();
    capture_drawers(&coord, &handle, 1);
    let store = coord.vector_store_for(&handle).expect("vector store");
    coord.turn_span_encoder_lane_off_for_testing(&handle, &EncoderModelSpec::floor(), "dead");
    let encoder = ScriptedSpanEncoder::failing(EncoderError::ModelDead("wrong call".into()));

    coord.run_span_encode_batch_with(&handle, Some(&encoder), &store, 8, NOW).expect("duty batch");

    assert_eq!(encoder.calls().load(Ordering::SeqCst), 0);
    assert_eq!(lane_detail(&coord, &handle, ENCODER_LANES[0]).as_deref(), Some("encoder off: dead"));
}
