use std::path::Path;

use aria_mcp::process_model_runtime::{judge_descriptor, member_descriptors, verify_installed_record};
use fact_extraction_kit_providers::{FactFinderPackage, OnnxTinyPackage};
use model_runtime_kit::protocol::runtime_failure_name;
use model_runtime_kit::{InstalledModelPackage, ModelPackageDescriptor};

pub(super) fn compile_descriptors(directory: &Path, selector: Option<&Path>)
    -> Result<Vec<(ModelPackageDescriptor, Option<String>)>, String> {
    let record = InstalledModelPackage::read(directory)?.ok_or("installed model package has no install record")?;
    verify_installed_record(directory)?;
    match record.kind.as_str() {
        "judge" => {
            let (descriptor, digest) = judge_descriptor(directory, selector)?;
            Ok(vec![(descriptor, Some(digest))])
        }
        "finder" => {
            let package = FactFinderPackage::load(directory, None)?;
            let descriptors = member_descriptors(&package)
                .map_err(|failure| format!("a finder member is refused ({})", runtime_failure_name(&failure)))?;
            Ok(descriptors.into_iter().map(|(_, descriptor)| (descriptor, None)).collect())
        }
        "extractor" => {
            let descriptor = OnnxTinyPackage::descriptor(directory, &record.weights_id)
                .map_err(|failure| format!("the extractor package is refused ({})", runtime_failure_name(&failure)))?;
            Ok(vec![(descriptor, None)])
        }
        other => Err(format!("packages of kind {other} do not compile ahead")),
    }
}

#[cfg(test)]
#[path = "compile_descriptors_tests.rs"]
mod tests;
