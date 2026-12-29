// codechi:test zit
// tests.rs: unit tests of the placement vocabulary.

use super::*;

#[test]
fn prints_the_shared_vocabulary() {
    assert_eq!(ComputePlacement::on(PlacementUnit::NeuralEngine, "coreml").to_string(), "neural-engine");
    assert_eq!(
        ComputePlacement::fallback(PlacementUnit::Cpu, "cpu", "Core ML provider refused").to_string(),
        "cpu (fallback: Core ML provider refused)"
    );
    assert_eq!(PlacementUnit::Gpu.as_str(), "gpu");
}
