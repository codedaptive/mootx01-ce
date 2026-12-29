//! The test seam `install_span_encoder_for_testing`. Twin of Swift
//! `installSpanEncoderForTestingReportsTheModel`.

use std::sync::Arc;

use genius_locus_kit::{DrainStatus, EstateCoordinator};

use crate::span_encoder_lane_support::{lane_detail, EstateStores, ScriptedSpanEncoder};

/// An encoder installed through the seam is the estate's encoder: the
/// span-encode drain detail names its model.
#[test]
fn install_span_encoder_for_testing_reports_the_model() {
    let stores = EstateStores::new();
    let mut coord = EstateCoordinator::new();
    let handle = stores.open(&mut coord);

    coord.install_span_encoder_for_testing(&handle, Arc::new(ScriptedSpanEncoder::live()));

    assert_eq!(
        lane_detail(&coord, &handle, DrainStatus::SPAN_ENCODE_NAME).as_deref(),
        Some("model: fake-span-encoder")
    );
    coord.close(&handle).expect("close");
}
