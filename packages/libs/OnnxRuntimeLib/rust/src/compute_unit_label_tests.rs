// codechi:test zit
use crate::ComputeUnit;

#[test]
fn each_unit_has_its_ladder_label() {
    let rows = [(ComputeUnit::NeuralEngine, "neural-engine"), (ComputeUnit::Gpu, "gpu"), (ComputeUnit::Cpu, "cpu")];
    for (unit, expected) in rows {
        assert_eq!(unit.label(), expected);
    }
}
