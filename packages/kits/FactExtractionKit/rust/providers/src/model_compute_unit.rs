//! The ModelRuntimeKit compute unit a fact-chain setting names.
//!
//! `FactComputeUnit` is the kit's configuration surface (the Tiny's
//! `extractor_unit`); the loads themselves walk ModelRuntimeKit's ladder, which
//! takes its own `ModelComputeUnit`. The two spell the same three units.

use fact_extraction_kit::FactComputeUnit;
use model_runtime_kit::ModelComputeUnit;

/// The `ModelComputeUnit` that is `unit`.
pub fn model_compute_unit(unit: FactComputeUnit) -> ModelComputeUnit {
    match unit {
        FactComputeUnit::NeuralEngine => ModelComputeUnit::NeuralEngine,
        FactComputeUnit::Gpu => ModelComputeUnit::Gpu,
        FactComputeUnit::Cpu => ModelComputeUnit::Cpu,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_fact_unit_is_the_model_unit_of_the_same_spelling() {
        for (unit, spelling) in [
            (FactComputeUnit::NeuralEngine, "neural-engine"),
            (FactComputeUnit::Gpu, "gpu"),
            (FactComputeUnit::Cpu, "cpu"),
        ] {
            assert_eq!(model_compute_unit(unit).as_str(), spelling);
        }
    }
}
