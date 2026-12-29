use std::{path::Path,sync::Arc};
use fact_extraction_kit::{FactExtractionObserver,FactExtractor};
use model_runtime_kit::RuntimeFailure;
use super::tiny_extractor_selected;

pub fn native_package_extractor_selected(package_path:&Path,owner_id:String,selector:Option<&Path>,
    threshold_mode:Option<fact_extraction_kit::FactRouterThresholdMode>,quality_levels:&std::collections::BTreeMap<String,u8>,
    judge:Option<&Path>,observer:Option<Arc<dyn FactExtractionObserver>>,
    jev:Option<fact_extraction_kit_providers::JevJudgeSetup>)->Result<Arc<dyn FactExtractor>,RuntimeFailure> {
    use fact_extraction_kit_providers::native_fact_package::NativeFactPackage;
    let package=NativeFactPackage::load(package_path).map_err(|error| match error {
        fact_extraction_kit::FactExtractionError::Unavailable(_) => RuntimeFailure::AssetMismatch,
        _ => RuntimeFailure::UnsupportedPackage,
    })?;
    match package {
        NativeFactPackage::Tiny(package) => tiny_extractor_selected(
            Path::new(&package.extractor_asset),Path::new(&package.extractor_tokenizer),
            &package.extractor_revision,owner_id,selector,threshold_mode,quality_levels,judge,observer,jev),

    }
}
