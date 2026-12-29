// codechi:test zut
use std::collections::BTreeSet;
use super::start_unit_for::start_unit_among;
use crate::ModelComputeUnit::{self, Cpu, Gpu, NeuralEngine};

#[test]
fn start_unit_among_starts_named_models_at_the_gpu() {
    let rows: [(&str, &[&str], Option<ModelComputeUnit>, &str, Option<&str>, ModelComputeUnit, ModelComputeUnit); 8] = [
        ("none named", &[], None, "m", None, NeuralEngine, NeuralEngine),
        ("model named", &["m"], None, "m", None, NeuralEngine, Gpu),
        ("package id named", &["pkg"], None, "m", Some("pkg"), NeuralEngine, Gpu),
        ("another name", &["other"], None, "m", Some("pkg"), NeuralEngine, NeuralEngine),
        ("preferring the GPU, named", &["m"], None, "m", None, Gpu, Gpu),
        ("preferring the CPU, named", &["m"], None, "m", None, Cpu, Cpu),
        ("named, start unit CPU", &["m"], Some(Cpu), "m", None, NeuralEngine, Cpu),
        ("not named, start unit GPU", &[], Some(Gpu), "m", None, NeuralEngine, Gpu),
    ];
    for (name, named, start, model, package_id, preferring, expected) in rows {
        let gpu_first: BTreeSet<String> = named.iter().map(|name| name.to_string()).collect();
        assert_eq!(start_unit_among(&gpu_first, start, model, package_id, preferring), expected, "{name}");
    }
}
