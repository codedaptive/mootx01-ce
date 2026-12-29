//! A judge package admitted in the mootai child from its own directory, never
//! by the product's load (FACTEXTRACTIONKIT_SPEC § Models in the mootai child).
//! Swift twin: `CoreAIHostedClassifier.admitted`.

use std::path::Path;

use model_runtime_kit::{ModelPackageDescriptor, ModelRuntimeBackend, RuntimeFailure};

use crate::fact_judge_package::{FactJudgePackage, JUDGE_MANIFEST_NAME};
use crate::fact_judge_runtime::{self, FactJudgeRuntimeBackend};

pub fn admit_judge(descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
    -> Result<Box<dyn ModelRuntimeBackend>, RuntimeFailure> {
    descriptor.validate_assets()?;
    let template = judge_template_sha256.ok_or(RuntimeFailure::UnsupportedPackage)?;
    let manifest_name = format!("judge/{JUDGE_MANIFEST_NAME}");
    let manifest = descriptor.assets.iter().find(|asset| asset.name == manifest_name)
        .ok_or(RuntimeFailure::UnsupportedPackage)?;
    let directory = Path::new(&manifest.path).parent().ok_or(RuntimeFailure::UnsupportedPackage)?;
    let package = FactJudgePackage::load(directory, template).map_err(|_| RuntimeFailure::UnsupportedPackage)?;
    if fact_judge_runtime::descriptor(&package)?.package_id != descriptor.package_id {
        return Err(RuntimeFailure::AssetMismatch);
    }
    let judge = package.loader.load().map_err(fact_judge_runtime::judge_load_failure)?;
    Ok(Box::new(FactJudgeRuntimeBackend::new(judge)))
}

#[cfg(test)]
#[path = "fact_judge_admission_tests.rs"]
mod tests;
