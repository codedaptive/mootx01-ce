// delta_feature_extractor/delta_type_impl.rs
//
// Inherent impl of `DeltaType`: its uppercase wire form.

use super::DeltaType;

impl DeltaType {
    /// Returns the canonical uppercase string representation.
    /// Stable uppercase wire form, compared byte-for-byte by conformance.
    pub fn as_str(&self) -> &'static str {
        match self {
            DeltaType::Static => "STATIC",
            DeltaType::Convergent => "CONVERGENT",
            DeltaType::Monotone => "MONOTONE",
            DeltaType::Oscillating => "OSCILLATING",
            DeltaType::Divergent => "DIVERGENT",
        }
    }
}
