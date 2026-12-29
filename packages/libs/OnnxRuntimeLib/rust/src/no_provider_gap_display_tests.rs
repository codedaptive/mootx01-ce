// codechi:test zit
use crate::{ComputeUnit, NoProviderGap};

#[test]
fn gap_text_names_the_unit() {
    let rows = [
        (ComputeUnit::NeuralEngine, "no neural-engine provider in this library"),
        (ComputeUnit::Gpu, "no gpu provider in this library"),
        (ComputeUnit::Cpu, "no cpu provider in this library"),
    ];
    for (unit, expected) in rows {
        assert_eq!(NoProviderGap { unit }.to_string(), expected);
    }
}
