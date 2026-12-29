use super::Form;
use model_runtime_kit::ModelComputeUnit;

pub(super) fn preferred_unit(form: Form) -> ModelComputeUnit {
    match form {
        Form::Fp16 => ModelComputeUnit::NeuralEngine,
        Form::Int8 => ModelComputeUnit::Gpu,
    }
}
