// codechi:test zit
use model_runtime_kit::compile_ahead::{self, CompileOutcome, ModelUnitCompile};
use model_runtime_kit::{process_policy, ModelComputeUnit, ModelHostError};

#[test]
fn compile_by_model_bars_the_gpu_after_a_refusal_noted_in_the_process() {
    let compile = || compile_ahead::compile_by_model("m", &[ModelComputeUnit::Gpu], |_, _| {},
        |_| Err(ModelHostError::Failed("gpu load failed".into())));
    let gpu = |outcome| vec![ModelUnitCompile { model: "m".into(), unit: ModelComputeUnit::Gpu, outcome }];
    assert_eq!(compile(), gpu(CompileOutcome::Failed("gpu load failed".into())));
    process_policy::note_engine_refusal();
    assert_eq!(compile(), gpu(CompileOutcome::BarredByEngineRefusal));
}
