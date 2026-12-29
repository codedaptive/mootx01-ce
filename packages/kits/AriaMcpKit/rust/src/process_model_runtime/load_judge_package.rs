use std::path::Path;
use fact_extraction_kit_providers::FactJudgePackage;
use fact_extraction_kit_providers::selector_package::installed_template_library;
use super::JudgeLoadRefusal;

pub(super) fn load_judge_package(directory: &Path, selector: &Path) -> Result<(FactJudgePackage, String), JudgeLoadRefusal> {
    let library=installed_template_library(selector).map_err(JudgeLoadRefusal::TemplateLibrary)?;
    let package=FactJudgePackage::load(directory,&library.digest).map_err(JudgeLoadRefusal::JudgeLoad)?;
    Ok((package,library.digest))
}
