use std::path::Path;

use model_runtime_kit::ModelComputeUnit;

use super::models::{compiled_with_gpu_rerun, CompilePackage};
use super::{Outcome, RequiredEncoder};

pub fn compile_line(outcome: &Outcome, models_dir: &Path, compile: Option<&CompilePackage>) -> String {
    let line = outcome.line();
    let (Some(compile), Outcome::Installed { id, .. } | Outcome::Unchanged { id }) = (compile, outcome) else { return line };
    if RequiredEncoder::of(id).is_none() { return line; }
    let report = compiled_with_gpu_rerun(compile, &models_dir.join(id), None, &ModelComputeUnit::ALL);
    format!("{line}{}", report.suffix())
}
