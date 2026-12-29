// distillation/injection_depth_impl.rs
//
// Inherent impl of `InjectionDepth`.

use super::InjectionDepth;

impl InjectionDepth {
    /// Derive injection depth from a confidence score.
    pub(super) fn from_confidence(confidence: f32) -> InjectionDepth {
        if confidence >= 0.7 {
            InjectionDepth::FactoidOnly
        } else if confidence >= 0.4 {
            InjectionDepth::FactoidWithMeta
        } else {
            InjectionDepth::FactoidWithProvenance
        }
    }
}
