// codechi:test zit
use super::{compile_by_model, CompileOutcome, ModelUnitCompile};
use crate::{ModelComputeUnit, ModelHostError};
use ModelComputeUnit::{Cpu, NeuralEngine};

type Load = fn(ModelComputeUnit) -> Result<(), ModelHostError>;

#[test]
fn compile_by_model_gives_each_unit_its_load_outcome() {
    let compiled = |unit, outcome| ModelUnitCompile { model: "m".into(), unit, outcome };
    let rows: [(&str, Load, Vec<ModelUnitCompile>); 2] = [
        ("every load succeeds", |_| Ok(()),
         vec![compiled(NeuralEngine, CompileOutcome::Compiled), compiled(Cpu, CompileOutcome::Compiled)]),
        ("every load fails: the first line of its error", |_| Err(ModelHostError::Failed("boom\ndetail".into())),
         vec![compiled(NeuralEngine, CompileOutcome::Failed("boom".into())), compiled(Cpu, CompileOutcome::Failed("boom".into()))]),
    ];
    let mut failures = 0;
    for (name, load, expected) in rows {
        let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_eq!(compile_by_model("m", &[NeuralEngine, Cpu], |_, _| {}, load), expected, "{name}");
        }));
        failures += usize::from(checked.is_err());
    }
    assert_eq!(failures, 0, "compile by model rows failed");
}
