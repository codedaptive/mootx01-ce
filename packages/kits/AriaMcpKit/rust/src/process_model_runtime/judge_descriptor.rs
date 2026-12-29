use std::path::Path;
use model_runtime_kit::ModelPackageDescriptor;
use model_runtime_kit::protocol::runtime_failure_name;
use super::{load_judge_package, JudgeLoadRefusal};

pub fn judge_descriptor(directory: &Path, selector: Option<&Path>) -> Result<(ModelPackageDescriptor, String), String> {
    let selector=selector.ok_or("a judge package needs the finder package installed first")?;
    let (package,digest)=load_judge_package(directory,selector).map_err(|refusal|match refusal {
        JudgeLoadRefusal::TemplateLibrary(reason)=>format!("the finder package's template library is refused: {reason}"),
        JudgeLoadRefusal::JudgeLoad(error)=>error.reason().to_owned(),
    })?;
    let descriptor=fact_extraction_kit_providers::fact_judge_runtime::descriptor(&package)
        .map_err(|failure|format!("the judge package is refused ({})",runtime_failure_name(&failure)))?;
    Ok((descriptor,digest))
}
