use std::sync::Arc;

use corpus_kit::encoder::EncoderError;
use genius_locus_kit::{DrainStatus, EstateCoordinator};

use crate::span_encoder_lane_support::{
    capture_drawer, lane_detail, EstateStores, ScriptedSpanEncoder, ENCODER_LANES, NOW,
};

#[test]
fn encode_failing_drain_detail_names_count_and_kind() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    coord.install_span_encoder_for_testing(
        &handle,
        Arc::new(ScriptedSpanEncoder::failing(EncoderError::InferenceFailed("x".into()))),
    );
    for _ in 0..3 {
        capture_drawer(&coord, &handle);
    }

    coord.run_span_encode_batch(&handle, NOW).expect("duty batch");
    coord.run_span_encode_batch(&handle, NOW).expect("second duty batch");
    let statuses = coord.drain_statuses_at(&handle, NOW).expect("drain statuses");
    assert_eq!(statuses.iter().find(|s| s.name == DrainStatus::SPAN_ENCODE_NAME).unwrap().pending, 3);
    for lane in ENCODER_LANES {
        assert_eq!(
            lane_detail(&coord, &handle, lane).as_deref(),
            Some("model: fake-span-encoder; encode failing: 3 (inference failed)"),
            "{lane}"
        );
    }
    coord.close(&handle).expect("close");
}

#[test]
fn encode_failing_token_clears_when_a_batch_encodes() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);
    coord.install_span_encoder_for_testing(
        &handle,
        Arc::new(ScriptedSpanEncoder::failing(EncoderError::InferenceFailed("x".into()))),
    );
    for _ in 0..3 {
        capture_drawer(&coord, &handle);
    }
    coord.run_span_encode_batch(&handle, NOW).expect("failing duty batch");
    for lane in ENCODER_LANES {
        assert_eq!(
            lane_detail(&coord, &handle, lane).as_deref(),
            Some("model: fake-span-encoder; encode failing: 3 (inference failed)"),
            "{lane}"
        );
    }

    coord.install_span_encoder_for_testing(&handle, Arc::new(ScriptedSpanEncoder::live()));
    coord.run_span_encode_batch(&handle, NOW).expect("successful duty batch");
    for lane in ENCODER_LANES {
        assert_eq!(lane_detail(&coord, &handle, lane).as_deref(), Some("model: fake-span-encoder"), "{lane}");
    }
    let statuses = coord.drain_statuses_at(&handle, NOW).expect("drain statuses");
    assert_eq!(statuses.iter().find(|s| s.name == DrainStatus::SPAN_ENCODE_NAME).unwrap().pending, 0);
    coord.close(&handle).expect("close");
}
