use crate::fact_extraction_host_registration::fact_extraction_host_registration;
use crate::fact_judge_package::FactJudgePackage;
use model_runtime_kit::compile_ahead::{self, ModelUnitCompile};
use model_runtime_kit::{ModelComputeUnit, ModelHostLoaders, RuntimeFailure};

/// Compiles `package`'s judge ahead on each of `units` through the fact-extraction host
/// registration, admitting it with `judge_template_sha256`; one outcome per unit.
/// `announce` hears each unit as its compile starts. A package whose descriptor cannot
/// be built gives that descriptor's failure.
pub fn compile_judge(package: &FactJudgePackage, judge_template_sha256: &str, units: &[ModelComputeUnit],
                     announce: impl Fn(&str, ModelComputeUnit) + 'static) -> Result<Vec<ModelUnitCompile>, RuntimeFailure> {
    let mut loaders = ModelHostLoaders::default();
    loaders.register_backend(fact_extraction_host_registration(|_| None));
    let descriptor = super::descriptor(package)?;
    Ok(compile_ahead::compile(&descriptor, &loaders, units, Some(judge_template_sha256), announce))
}
