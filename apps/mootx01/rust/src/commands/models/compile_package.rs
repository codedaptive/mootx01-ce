use std::path::Path;

use model_runtime_kit::ModelComputeUnit;

use super::CompileReport;

pub type CompilePackage = Box<dyn Fn(&Path, Option<&Path>, &[ModelComputeUnit]) -> CompileReport>;
