use crate::engine_rung_is_coreml::engine_rung_is_coreml;
use model_runtime_kit::process_policy::is_coreml_contention;
use model_runtime_kit::{ModelComputeUnit, RungFailure};
use onnx_runtime_lib::{ListRefusalClass, RungError};

pub(crate) fn rung_failure_on(unit: ModelComputeUnit, error: RungError, engine_is_coreml: bool) -> RungFailure<String> {
    match &error {
        RungError::Gap(_) => RungFailure::Absent(error.to_string()),
        RungError::Failed { refusals, .. } => match refusals.iter()
            .find(|refusal| engine_rung_is_coreml(unit, engine_is_coreml) && is_coreml_contention(&refusal.error)) {
            Some(refusal) => RungFailure::Refused(refusal.error.clone()),
            None if refusals.iter().any(|refusal| matches!(refusal.class,
                ListRefusalClass::NoSuchFile | ListRefusalClass::InvalidProtobuf | ListRefusalClass::InvalidGraph)) =>
                RungFailure::Asset(error.to_string()),
            None => RungFailure::Failed(error.to_string()),
        },
        RungError::Providers(_) => RungFailure::Absent(error.to_string()),
    }
}
