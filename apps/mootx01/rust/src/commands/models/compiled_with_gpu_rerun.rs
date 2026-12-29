use std::path::Path;

use model_runtime_kit::ModelComputeUnit;

use super::{CompilePackage, CompileReport};

pub fn compiled_with_gpu_rerun(compile: &CompilePackage, directory: &Path, selector: Option<&Path>,
                               units: &[ModelComputeUnit]) -> CompileReport {
    let first = compile(directory, selector, units);
    if !first.is_barred() { return first; }
    first.replacing_barred(&compile(directory, selector, &[ModelComputeUnit::Gpu]))
}
