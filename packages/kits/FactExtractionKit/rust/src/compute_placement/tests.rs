// codechi:test zut
use super::*;
use FactComputeUnit::*;

#[test]
fn the_unit_spelling() {
    assert_eq!(FactComputeUnit::ALL, [NeuralEngine, Gpu, Cpu]);
    for unit in FactComputeUnit::ALL { assert_eq!(FactComputeUnit::named(unit.as_str()), Some(unit)); }
    assert_eq!(FactComputeUnit::named("neural_engine"), None);
}
