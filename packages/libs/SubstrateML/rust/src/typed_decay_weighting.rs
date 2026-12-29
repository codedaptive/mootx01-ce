// typed_decay_weighting.rs
//
// Type-specific exponential decay weights per SUBSTRATEML_SPEC § 5.24.1.
//
// The distillation pipeline treats different feature categories as analogous to
// frequency bands in diffusion noise schedules — high-frequency features (NUM)
// decay fastest, low-frequency features (ENT) persist longest:
//
//   λ by type: ENT=0.1, REL=0.2, TMP=0.5, NUM=0.8
//
// Implements the type-aware temporal weight:
//   w_i(f) = exp(-λ_{type(f)} × Δt_i)
//
// And the weighted document frequency per SUBSTRATEML_SPEC § 5.24.1:
//   W(type(f)) = Σ_{i=1}^{M} exp(-λ × age_i)            type-aware normalizer
//   df_w(f)    = [Σ_{i: X_{if}=1} exp(-λ × age_i)] / W(type(f))
//
// Used by:
//   DistillationScorer — Stage 4 temporal weighting
//   DistillationPipeline — feature score computation
//
// This root is over 150 lines only because of its inline tests.

mod distillation_feature_type;
mod distillation_feature_type_impl;
mod typed_decay_weighting_impl;

pub use distillation_feature_type::DistillationFeatureType;

/// Type-specific exponential decay weighting for distillation features.
/// Pure computation namespace; no state, no I/O.
pub struct TypedDecayWeighting;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weight_monotone() {
        for kind in [DistillationFeatureType::Entity, DistillationFeatureType::Relation,
                     DistillationFeatureType::Temporal, DistillationFeatureType::Numerical] {
            let w0 = TypedDecayWeighting::weight(kind, 0.0);
            let w1 = TypedDecayWeighting::weight(kind, 1.0);
            let w5 = TypedDecayWeighting::weight(kind, 5.0);
            assert!(w0 > w1);
            assert!(w1 > w5);
        }
    }

    #[test]
    fn uniform_half_present_is_half() {
        let reference = 1_000_000.0;
        let all = [reference; 6];
        let present = [reference; 3];
        let result = TypedDecayWeighting::weighted_doc_frequency(
            DistillationFeatureType::Entity, &present, &all, reference, 86_400.0);
        assert!((result - 0.5).abs() < 1e-5);
    }

    #[test]
    fn recent_weighs_more() {
        let reference = 10_000_000.0;
        let old = reference - 100.0 * 86_400.0;
        let recent = reference;
        let all = [old, recent];
        let recent_weight = TypedDecayWeighting::weighted_doc_frequency(
            DistillationFeatureType::Entity, &[recent], &all, reference, 86_400.0);
        let old_weight = TypedDecayWeighting::weighted_doc_frequency(
            DistillationFeatureType::Entity, &[old], &all, reference, 86_400.0);
        assert!(recent_weight > old_weight);
        assert!(recent_weight > 0.99);
    }

    #[test]
    fn decay_lambda_entity() {
        assert_eq!(DistillationFeatureType::Entity.decay_lambda(), 0.1_f32);
    }

    #[test]
    fn decay_lambda_relation() {
        assert_eq!(DistillationFeatureType::Relation.decay_lambda(), 0.2_f32);
    }

    #[test]
    fn decay_lambda_temporal() {
        assert_eq!(DistillationFeatureType::Temporal.decay_lambda(), 0.5_f32);
    }

    #[test]
    fn decay_lambda_numerical() {
        assert_eq!(DistillationFeatureType::Numerical.decay_lambda(), 0.8_f32);
    }

    #[test]
    fn weight_at_age_zero_is_one() {
        let w = TypedDecayWeighting::weight(DistillationFeatureType::Entity, 0.0);
        assert_eq!(w, 1.0_f32);
    }

    #[test]
    fn weight_negative_age_clamped_to_one() {
        // Negative age (future timestamp) is clamped to 0 → weight = 1.0.
        let w = TypedDecayWeighting::weight(DistillationFeatureType::Numerical, -3.0);
        assert_eq!(w, 1.0_f32);
    }

    #[test]
    fn weighted_doc_frequency_empty_returns_zero() {
        let wdf = TypedDecayWeighting::weighted_doc_frequency(
            DistillationFeatureType::Entity,
            &[],
            &[],
            1_000_000.0,
            86_400.0,
        );
        assert_eq!(wdf, 0.0_f32);
    }

    #[test]
    fn weighted_doc_frequency_full_presence_returns_one() {
        // When presence = all memories, df_w = W / W = 1.0.
        let timestamps = [1_000_000.0_f64, 1_086_400.0_f64, 1_172_800.0_f64];
        let reference = 1_259_200.0_f64;
        let wdf = TypedDecayWeighting::weighted_doc_frequency(
            DistillationFeatureType::Entity,
            &timestamps,
            &timestamps,
            reference,
            86_400.0,
        );
        assert!((wdf - 1.0_f32).abs() < 1e-6_f32, "got {wdf}");
    }

    #[test]
    fn weighted_doc_frequency_no_presence_returns_zero() {
        let all_timestamps = [1_000_000.0_f64, 1_086_400.0_f64];
        let reference = 1_259_200.0_f64;
        let wdf = TypedDecayWeighting::weighted_doc_frequency(
            DistillationFeatureType::Entity,
            &[],   // no presence
            &all_timestamps,
            reference,
            86_400.0,
        );
        assert_eq!(wdf, 0.0_f32);
    }

    #[test]
    fn as_str_canonical_tags() {
        assert_eq!(DistillationFeatureType::Entity.as_str(),    "ENT");
        assert_eq!(DistillationFeatureType::Relation.as_str(),  "REL");
        assert_eq!(DistillationFeatureType::Temporal.as_str(),  "TMP");
        assert_eq!(DistillationFeatureType::Numerical.as_str(), "NUM");
    }
}
