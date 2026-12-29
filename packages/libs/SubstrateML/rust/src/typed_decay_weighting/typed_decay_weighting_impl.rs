// typed_decay_weighting/typed_decay_weighting_impl.rs
//
// Inherent impl of `TypedDecayWeighting`.

use super::{DistillationFeatureType, TypedDecayWeighting};

impl TypedDecayWeighting {
    /// Temporal weight for a feature observation at `age_in_units` time units
    /// before the reference date.
    ///
    /// Formula: w = exp(-λ × age_in_units)
    ///
    /// Negative ages are clamped to 0 (future timestamps treated as present).
    /// Returns 1.0 at age 0.
    pub fn weight(feature_type: DistillationFeatureType, age_in_units: f32) -> f32 {
        let lambda = feature_type.decay_lambda();
        f32::exp(-lambda * age_in_units.max(0.0))
    }

    /// Weighted document frequency df_w(f) per SUBSTRATEML_SPEC § 5.24.1.
    ///
    /// Computes how much of the cluster's total temporal weight is attributable
    /// to observations where feature f is present:
    ///
    ///   W(type(f)) = Σ_{i=1}^{M} exp(-λ × age_i)   type-aware normalizer over all M memories
    ///   df_w(f)    = [Σ_{i: X_{if}=1} exp(-λ × age_i)] / W(type(f))
    ///
    /// where age_i = (reference_epoch_secs − timestamp_i) / time_unit_secs.
    ///
    /// Timestamps are f64 Unix epoch seconds. Age arithmetic is f64 to preserve
    /// precision; the final weight computation is f32.
    ///
    /// Returns 0.0 when `all_memory_epoch_secs` is empty or total weight is zero.
    pub fn weighted_doc_frequency(
        feature_type: DistillationFeatureType,
        presence_epoch_secs: &[f64],
        all_memory_epoch_secs: &[f64],
        reference_epoch_secs: f64,
        time_unit_secs: f64,
    ) -> f32 {
        if all_memory_epoch_secs.is_empty() {
            return 0.0;
        }

        let lambda = feature_type.decay_lambda();

        // Converts a timestamp (f64 epoch secs) to its f32 decay weight.
        let age_weight = |ts: f64| -> f32 {
            let age_units = ((reference_epoch_secs - ts) / time_unit_secs).max(0.0) as f32;
            f32::exp(-lambda * age_units)
        };

        // W(type(f)): sum of weights across all M memories.
        let total_weight: f32 = all_memory_epoch_secs.iter().map(|&ts| age_weight(ts)).sum();
        if total_weight <= 0.0 {
            return 0.0;
        }

        // Numerator: sum of weights only where feature f is present.
        let presence_weight: f32 = presence_epoch_secs.iter().map(|&ts| age_weight(ts)).sum();

        presence_weight / total_weight
    }
}
