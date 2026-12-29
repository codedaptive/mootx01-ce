// codechi:test rit
//! `moot_estate_status` `encoders`: a registered cross encoder is reported once
//! per lane with its placement.

use std::sync::Arc;

use aria_mcp::estate_registry::EstateRegistry;

use crate::test_support::SelectedV2Session;

use super::reported_only_pair_scorer::ReportedOnlyPairScorer;
use super::support::{empty_args, is_success, status_data};

// ---------------------------------------------------------------------------
// Encoder placement: the live provider reads `encoder_placements`
// ---------------------------------------------------------------------------

#[test]
fn estate_status_reports_a_registered_cross_encoder() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let profile = corpus_kit::encoder::CrossEncoderProfile::minilm_l6();
    let model_id = profile.model_id.clone();
    session.coord.lock().unwrap()
        .register_pair_scorer(&session.default.handle, Arc::new(ReportedOnlyPairScorer(profile)));
    let result = session.call("moot_estate_status", &empty_args()).expect("status");
    assert!(is_success(&result), "status must succeed: {result}");
    // One report per lane; the bulk lane shares the recall lane's scorer under
    // the default settings (both lanes request the engine).
    assert_eq!(status_data(&result)["encoders"], serde_json::json!([
        {"kind": "cross", "lane": "recall", "model_id": model_id, "requested_unit": "neural-engine", "unit": "cpu"},
        {"kind": "cross", "lane": "bulk", "model_id": model_id, "requested_unit": "neural-engine", "unit": "cpu"},
    ]));
}
