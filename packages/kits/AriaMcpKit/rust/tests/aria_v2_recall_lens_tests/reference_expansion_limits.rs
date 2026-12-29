// codechi:test rit
//! Distilled recall's reply does not depend on the reference-expansion limits.

use aria_mcp::v2::recall_lens::*;
use serving_lib::JsonValue;
use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};
use context_distill_lib::complete_content::ReferenceExpansionLimits;

use super::support::{arguments, settings_limits};

/// A heading, then one line repeated 30 times, the probe term in the repeated
/// line. It has the shape of the skim fixture in `aria_v2_wire_parity_tests/skim_reference_limits.rs`,
/// where complete-form expansion bounds decide the output.
fn limits_probe_body() -> String {
    const LINE: &str = "The limits-probe review covered the reactor schedule, the uptime figures, and the staffing plan in detail for the whole group.\n";
    format!("## Limits probe\n{}Review complete.", LINE.repeat(30))
}

/// Runs `execute_distilled_recall` on the registry's default estate and returns
/// the reply as the JSON value the wire carries.
fn distilled_data(
    registry: &aria_mcp::estate_registry::EstateRegistry,
    request: &V2RecallLensRequest,
    now_millis: i64,
    limits: &ReferenceExpansionLimits,
) -> serde_json::Value {
    let data = {
        let coordinator = registry.default.coord.lock().unwrap();
        execute_distilled_recall(&coordinator, &registry.default.handle, request, now_millis, limits)
            .expect("distilled recall")
    };
    serde_json::to_value(&data).unwrap()
}

/// Twin of Swift `distilledRecallReplyIsInvariantToReferenceExpansionLimits`.
///
/// This test cannot prove that the limits are forwarded: nothing on this path
/// shows them. With the default compression strategy the distilled text comes
/// from the intent-span converter, and `ContextDistiller::distill_with_selection_budget`
/// reads the reference-expansion limits only on its complete-form branch
/// (`packages/libs/ContextDistillLib/rust/src/distiller.rs`). What the test
/// pins instead: non-default bounds and a pinned instant are accepted, and the
/// emitted rows and savings equal the settings-default run at the same instant.
/// If the emitted text starts to depend on the bounds, this test goes red and
/// the change needs a ruling.
#[test]
fn distilled_recall_reply_is_invariant_to_reference_expansion_limits() {
    // Capture instant in epoch milliseconds, before the pinned recall instant.
    const NOW: i64 = 1_700_000_000_000;
    // Epoch milliseconds: the millisecond form of the Swift twin's pinned
    // Date(timeIntervalSince1970: 1_800_000_000).
    const PINNED_NOW: i64 = 1_800_000_000_000;
    let settings = settings_limits();
    // A one-byte bound would reject over-limit complete-form reference expansion; the intent-span converter used here does not read it.
    let restrictive = ReferenceExpansionLimits::new(1, 64);
    assert_ne!(restrictive, settings, "the candidate bounds must differ from the settings bounds");

    let registry = aria_mcp::estate_registry::EstateRegistry::new_inmemory_with(
        aria_mcp::estate_registry::EstateOpening::TRANSIENT,
    );
    let body = limits_probe_body();
    let id = {
        let mut coordinator = registry.default.coord.lock().unwrap();
        let frame = CaptureFrame::new(
            body.as_str(), CaptureChannel::Typed, "notes", LatticeAnchor::udc("0"),
            "v2-recall-lens-test", "test-v1",
        );
        // Impatient so the row is in the lexical index before the question runs.
        coordinator
            .capture_with_mode(&registry.default.handle, frame, NOW, genius_locus_kit::WriteMode::Impatient)
            .expect("capture")
            .id
    };
    let request = V2RecallLensRequest::decode(
        V2RecallLensOperation::RecallDistilled,
        &arguments([
            ("query", JsonValue::String("limits-probe".to_owned())),
            ("limit", JsonValue::Integer(10)),
        ]),
    )
    .expect("request");

    let baseline = distilled_data(&registry, &request, PINNED_NOW, &settings);
    let candidate = distilled_data(&registry, &request, PINNED_NOW, &restrictive);

    // Non-vacuity: the comparison below must compare one real emitted row.
    let rows = baseline["results"].as_array().expect("results array");
    assert_eq!(rows.len(), 1, "the probe returns its one captured body: {baseline}");
    assert_eq!(rows[0]["id"].as_str(), Some(id.as_str()), "{baseline}");
    assert!(rows[0]["distilled"].as_str().is_some_and(|text| !text.is_empty()), "{baseline}");
    assert_eq!(candidate, baseline, "bounds and instant must not change the emitted rows or savings");
}
