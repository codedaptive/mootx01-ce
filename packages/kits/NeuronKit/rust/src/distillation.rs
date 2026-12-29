// distillation.rs
//
// Thin NeuronKit lens wrapper over SubstrateML.DistillationPipeline.
//
// Responsibilities:
//   1. Define the NeuronKit lens result shape (DistillationLensResult + InjectionDepth).
//   2. Provide distill_cluster() which calls DistillationPipeline::run_with_rendering()
//      and projects DistillationOutput → DistillationLensResult.
//
// No pipeline logic in this file. See SubstrateML/distillation_pipeline.rs.
// Layer discipline: no I/O, no state, no estate access. Pure function.
//
// InjectionDepth thresholds must stay in lockstep across both ports.

mod distillation_lens_result;
mod injection_depth;
mod injection_depth_impl;
mod distill_cluster;
mod noop_extractor;

pub use distillation_lens_result::DistillationLensResult;
pub use injection_depth::InjectionDepth;
pub use distill_cluster::distill_cluster;
pub use noop_extractor::noop_extractor;

#[cfg(test)]
use context_distill_lib::complete_content::ReferenceExpansionLimits;

#[cfg(test)]
mod tests {
    use super::*;
    use substrate_ml::distillation_pipeline::DistillationInput;

    fn make_input(contents: Vec<&str>) -> DistillationInput {
        DistillationInput::new(
            contents.into_iter().map(|s| s.to_string()).collect(),
            None,
            "test-cluster-id",
            vec!["src-1".to_string(), "src-2".to_string()],
        )
    }

    // pass-through: distilled_text from output reaches lens result unchanged.
    // Uses the no-op extractor explicitly so the pipeline produces a failure
    // output (no features → no factoid). Verifies the lens pass-through contract.
    #[test]
    fn stub_pass_through_fields() {
        let input = make_input(vec!["memory one", "memory two", "memory three"]);
        // Explicit no-op: noop_extractor returns empty feature lists, so the
        // pipeline fails. Pass Some(noop_extractor) to bypass the HMM default.
        // Explicit render bounds: this test reads distilled_text.
        let result = distill_cluster(
            &input,
            Some(noop_extractor),
            Some(ReferenceExpansionLimits::new(8_388_608, 64)),
        );
        // No-op extractor produces no features → pipeline fails.
        assert!(!result.succeeded);
        assert_eq!(result.distilled_text, "");
        assert_eq!(result.confidence, 0.0);
    }

    // InjectionDepth threshold: conf=0.85 → FactoidOnly
    #[test]
    fn injection_depth_factoid_only() {
        assert_eq!(
            InjectionDepth::from_confidence(0.85),
            InjectionDepth::FactoidOnly
        );
        // Boundary: exactly 0.7
        assert_eq!(
            InjectionDepth::from_confidence(0.7),
            InjectionDepth::FactoidOnly
        );
    }

    // InjectionDepth threshold: conf=0.55 → FactoidWithMeta
    #[test]
    fn injection_depth_factoid_with_meta() {
        assert_eq!(
            InjectionDepth::from_confidence(0.55),
            InjectionDepth::FactoidWithMeta
        );
        // Boundary: exactly 0.4
        assert_eq!(
            InjectionDepth::from_confidence(0.4),
            InjectionDepth::FactoidWithMeta
        );
    }

    // InjectionDepth threshold: conf=0.30 → FactoidWithProvenance
    #[test]
    fn injection_depth_factoid_with_provenance() {
        assert_eq!(
            InjectionDepth::from_confidence(0.30),
            InjectionDepth::FactoidWithProvenance
        );
        // Boundary: just below 0.4
        assert_eq!(
            InjectionDepth::from_confidence(0.3999),
            InjectionDepth::FactoidWithProvenance
        );
    }

    // injection_depth field is present on the result struct.
    #[test]
    fn result_has_injection_depth_field() {
        let input = make_input(vec!["a", "b", "c"]);
        // None → HMM extractor (production default). Single-character inputs
        // yield no semantic features, so confidence = 0.0 → FactoidWithProvenance.
        // Render off: this test reads only injection_depth.
        let result = distill_cluster(&input, None, None);
        assert_eq!(result.injection_depth, InjectionDepth::FactoidWithProvenance);
    }
}
