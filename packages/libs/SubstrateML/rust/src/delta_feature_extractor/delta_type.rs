// delta_feature_extractor/delta_type.rs
//
// `DeltaType`: the five-class trajectory label.

/// Five-class trajectory label for a feature sequence.
/// String representation is uppercase ASCII.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeltaType {
    Static,
    Convergent,
    Monotone,
    Oscillating,
    Divergent,
}
