use fact_extraction_kit::FactRouterThresholdMode;
use fact_extraction_kit_providers::FactFinderPackage;
use std::path::Path;

pub(super) fn load_finder_package(directory: &Path, threshold_mode: Option<FactRouterThresholdMode>) -> Result<FactFinderPackage, String> {
    FactFinderPackage::load(directory, threshold_mode)
}
