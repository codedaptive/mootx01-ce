//! The compute unit a setting value names.

use corpus_kit::encoder::PlacementUnit;

/// The unit a setting value names, in the wire's spelling.
pub fn unit_named(text: &str) -> Option<PlacementUnit> {
    match text {
        "neural-engine" => Some(PlacementUnit::NeuralEngine),
        "gpu" => Some(PlacementUnit::Gpu),
        "cpu" => Some(PlacementUnit::Cpu),
        _ => None,
    }
}
