// codechi:test rit
//! Distillation lens conformance tests for the cross-language gate.
//!
//! Drives the `cluster_5` fixture through `distill_cluster` and asserts the
//! field values in the cross-language contract below.
//!
//! cluster_5: Alice+CERN appear in 4/5 memories (df=0.8 > τ_maj for M=5),
//! M5 has no features. The capitalization-heuristic default_extractor produces
//! succeeded=true and confidence >= 0.7 on this fixture.
//!
//! Cross-language contract:
//!   - Some(render_limits) renders the complete source-ordered text of the
//!     distinct units into distilled_text; None leaves distilled_text empty
//!   - every field other than distilled_text is identical with rendering on or off
//!   - confidence matches the pipeline output (pass-through)
//!   - injection_depth == FactoidOnly for confidence >= 0.7

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use neuron_kit::{distill_cluster, InjectionDepth};
use substrate_ml::distillation_pipeline::{DistillationInput, DistillationPipeline};

// Render bounds for the tests that read distilled_text: 8 MiB of expanded
// output, at most 64 times the input. These are the values the SubstrateML
// pipeline tests use. The lens and the pipeline take no default bounds, so every
// call that renders names them explicitly. A call passing None does not render.
fn render_limits() -> ReferenceExpansionLimits {
    ReferenceExpansionLimits::new(8_388_608, 64)
}

// cluster_5 fixture.
// Cluster ID "test-cluster-dp2" avoids collision with existing pipeline tests.
fn cluster_5() -> DistillationInput {
    DistillationInput::new(
        vec![
            "Research by Alice at CERN on particle physics".to_string(),
            "The lab where Alice works is CERN facility".to_string(),
            "Studies conducted by Alice show CERN advances science".to_string(),
            "Data from CERN shows Alice leading breakthrough research".to_string(),
            "Maintenance was completed on schedule today".to_string(),
        ],
        None,
        "test-cluster-dp2",
        (0..5).map(|i| format!("src-{i}")).collect(),
    )
}

// Complete rendering retains distinct units in source order.
// Pins the byte-exact rendering (§13.9).
#[test]
fn cluster_5_distilled_text_renders_byte_exact() {
    let input = cluster_5();
    let result = distill_cluster(
        &input,
        Some(DistillationPipeline::default_extractor),
        Some(render_limits()),
    );
    assert!(
        result.succeeded,
        "pipeline should succeed for cluster_5; failure_reason={:?}",
        result.failure_reason
    );
    assert_eq!(
        result.distilled_text,
        "Research by Alice at CERN on particle physics\n\
         The lab where Alice works is CERN facility\n\
         Studies conducted by Alice show CERN advances science\n\
         Data from CERN shows Alice leading breakthrough research\n\
         Maintenance was completed on schedule today"
    );
}

// confidence is passed through from DistillationOutput unchanged.
// Running the pipeline directly and through the lens must yield identical confidence.
// Both calls take the same render limits, so the pair renders the same way.
#[test]
fn cluster_5_confidence_pass_through() {
    let input = cluster_5();
    let limits = render_limits();
    let pipeline_output = DistillationPipeline::run(
        &input,
        DistillationPipeline::default_extractor,
        false,
        limits,
    );
    let lens_result = distill_cluster(
        &input,
        Some(DistillationPipeline::default_extractor),
        Some(limits),
    );
    assert!(
        (lens_result.confidence - pipeline_output.confidence).abs() < 1e-6,
        "lens confidence must match pipeline confidence: lens={} pipeline={}",
        lens_result.confidence,
        pipeline_output.confidence
    );
}

// Paired Some/None on the successful fixture. Rendering changes distilled_text
// and nothing else: Some(render_limits) yields the non-empty rendered text, None
// yields an empty text, and every other field is identical.
#[test]
fn cluster_5_render_limits_some_and_none_differ_only_in_distilled_text() {
    let input = cluster_5();
    let rendered = distill_cluster(
        &input,
        Some(DistillationPipeline::default_extractor),
        Some(render_limits()),
    );
    let unrendered = distill_cluster(&input, Some(DistillationPipeline::default_extractor), None);
    assert!(
        !rendered.distilled_text.is_empty(),
        "Some(render_limits) must render non-empty distilled_text for cluster_5"
    );
    assert_eq!(
        unrendered.distilled_text, "",
        "None must leave distilled_text empty"
    );
    // Clear the rendered text on a copy, then compare every remaining field in
    // one assertion. DistillationLensResult derives PartialEq, so a field added
    // later is compared here without editing this test.
    let mut structure = rendered.clone();
    structure.distilled_text.clear();
    assert_eq!(
        structure, unrendered,
        "Some and None must differ only in distilled_text"
    );
}

// injection_depth == FactoidOnly for cluster_5.
// cluster_5 produces confidence >= 0.7 with default_extractor, placing it in
// the FactoidOnly range (conf >= 0.7) per InjectionDepth thresholds.
// This test reads no rendered text, so it passes None.
#[test]
fn cluster_5_injection_depth_factoid_only() {
    let input = cluster_5();
    let result = distill_cluster(&input, Some(DistillationPipeline::default_extractor), None);
    assert!(
        result.confidence >= 0.7,
        "expected confidence >= 0.7 for cluster_5, got {}",
        result.confidence
    );
    assert_eq!(
        result.injection_depth,
        InjectionDepth::FactoidOnly,
        "expected FactoidOnly for confidence >= 0.7"
    );
}
