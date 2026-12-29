//! The dead span-encoder lane (GENIUSLOCUSKIT_SPEC § Span encoder activation,
//! "Dead lane"): a lane-fatal encode error turns the lane off for the rest of
//! the open, every honour point sees it off, and a reopen brings it back.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use corpus_kit::encoder::{EncoderError, PlacementUnit};
use genius_locus_kit::fact_vectors::FactProbe;
use genius_locus_kit::{EncoderComputeUnits, EncoderLane, EncoderPlacementKind, EstateCoordinator};
use locus_kit::kg_fact::KGFactOrigin;

use crate::span_encoder_lane_guard_support::CountingModelResolver;
use crate::span_encoder_lane_support::{
    capture_drawer, lane_detail, EstateStores, ScriptedSpanEncoder, ENCODER_LANES, FAKE_MODEL_ID, NOW,
};

/// An encode by the span-encode duty that meets `ModelDead("x")` turns the
/// lane off: both encoder lanes read the cause and the drawer stays owed.
#[test]
fn dead_lane_drain_detail_names_the_cause() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    coord.install_span_encoder_for_testing(
        &handle,
        Arc::new(ScriptedSpanEncoder::failing(EncoderError::ModelDead("x".into()))),
    );
    capture_drawer(&coord, &handle);

    coord.run_span_encode_batch(&handle, NOW).expect("duty batch");

    for lane in ENCODER_LANES {
        assert_eq!(
            lane_detail(&coord, &handle, lane).as_deref(),
            Some("encoder off: encode model dead (x)"),
            "{lane}"
        );
    }
    let estate = coord.estate_for(&handle).unwrap();
    assert!(estate.count_span_index_debt().unwrap() > 0, "the drawer stays owed");
    coord.close(&handle).expect("close");
}

/// Once the lane is dead every honour point sees it off, with no encode
/// reaching the model; a close and reopen gives a live lane again.
#[test]
fn dead_lane_is_honoured_until_the_estate_reopens() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    let encoder = ScriptedSpanEncoder::failing(EncoderError::ModelDead("x".into()));
    let calls = encoder.calls();
    coord.install_span_encoder_for_testing(&handle, Arc::new(encoder));
    capture_drawer(&coord, &handle);
    coord.run_span_encode_batch(&handle, NOW).expect("duty batch");
    let reached = calls.load(Ordering::SeqCst);
    coord
        .add_kg_fact_with_id_and_origin(&handle, "fact-dead-lane", "alpha project", "is owned by", "the beta team", "",
            &KGFactOrigin::default(), NOW)
        .expect("file fact");
    coord.run_span_encode_batch(&handle, NOW).expect("a later duty batch");
    coord.install_span_encoder_for_testing(&handle, Arc::new(ScriptedSpanEncoder::live()));

    let dead = Err(EncoderError::ModelDead("encode model dead (x)".into()));
    let registered = coord.registered_span_encoder(&handle).expect("the dead-lane marker");
    let rows: [(&str, bool); 9] = [
        ("registered encoder refuses with the cause", registered.encode_query("q") == dead),
        ("registered encoder keeps the dead model", registered.spec().model_id == FAKE_MODEL_ID),
        ("no recall lane encoder", coord.span_encoder_for_lane(&handle, EncoderLane::Recall, NOW).is_none()),
        ("no bulk lane encoder", coord.span_encoder_for_lane(&handle, EncoderLane::Bulk, NOW).is_none()),
        ("no span placement", !coord.encoder_placements(&handle).iter().any(|r| r.kind == EncoderPlacementKind::Span)),
        ("text probe reads nothing", coord.facts_nearest(&handle, &FactProbe::Text("alpha".into()), 5).unwrap().is_empty()),
        ("no encode reached the model after the death", calls.load(Ordering::SeqCst) == reached),
        ("the fact stays owed", coord.estate_for(&handle).unwrap().count_fact_vector_debt().unwrap() > 0),
        (
            "a later install leaves the lane off",
            lane_detail(&coord, &handle, ENCODER_LANES[0]).as_deref() == Some("encoder off: encode model dead (x)"),
        ),
    ];
    for (row, holds) in rows {
        assert!(holds, "{row}");
    }

    coord.close(&handle).expect("close");
    let reopened = stores.open(&mut coord);
    coord.install_span_encoder_for_testing(&reopened, Arc::new(ScriptedSpanEncoder::live()));
    assert_eq!(lane_detail(&coord, &reopened, ENCODER_LANES[0]).as_deref(), Some("model: fake-span-encoder"));
    coord.close(&reopened).expect("close");
}

/// A lane-fatal error from the bulk lanes' own load turns the lane off with
/// the step `bulk lane load`.
#[test]
fn dead_lane_from_the_bulk_lane_load_names_its_step() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    coord.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Cpu });
    coord.install_span_encoder_maker(Some(Box::new(|_, _, _, _| Err(EncoderError::ModelDead("bulk dead".into())))));
    coord.install_span_encoder_for_testing(&handle, Arc::new(ScriptedSpanEncoder::live()));
    coord.set_model_directory_resolver(Box::new(CountingModelResolver(Arc::new(AtomicUsize::new(0)))));

    assert!(coord.span_encoder_for_lane(&handle, EncoderLane::Bulk, NOW).is_none());

    for lane in ENCODER_LANES {
        assert_eq!(
            lane_detail(&coord, &handle, lane).as_deref(),
            Some("encoder off: bulk lane load model dead (bulk dead)"),
            "{lane}"
        );
    }
    assert!(coord.span_encoder_for_lane(&handle, EncoderLane::Recall, NOW).is_none(), "the recall lane is off too");
    coord.close(&handle).expect("close");
}
