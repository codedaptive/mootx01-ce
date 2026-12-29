use std::{path::Path,sync::Arc};
use fact_extraction_kit::{FactExtractionObserver,FactExtractor};
use model_runtime_kit::RuntimeFailure;
use super::native_extractor::native_extractor;
use super::selection::Selection;

pub fn tiny_extractor_selected(onnx_asset:&Path,tokenizer:&Path,version:&str,owner_id:String,selector:Option<&Path>,
    threshold_mode:Option<fact_extraction_kit::FactRouterThresholdMode>,quality_levels:&std::collections::BTreeMap<String,u8>,
    judge:Option<&Path>,observer:Option<Arc<dyn FactExtractionObserver>>,
    jev:Option<fact_extraction_kit_providers::JevJudgeSetup>)->Result<Arc<dyn FactExtractor>,RuntimeFailure> {
    let selection=selection(selector,threshold_mode,quality_levels,judge)?;
    native_extractor(onnx_asset,tokenizer,version,owner_id,if selection.is_some(){64}else{16},selection,observer,jev)
}

fn selection<'a>(selector:Option<&'a Path>,threshold_mode:Option<fact_extraction_kit::FactRouterThresholdMode>,
    quality_levels:&'a std::collections::BTreeMap<String,u8>,judge:Option<&'a Path>)->Result<Option<Selection<'a>>,RuntimeFailure> {
    match (selector,judge) {
        (None,Some(_)) => Err(RuntimeFailure::UnsupportedPackage),
        (selector,judge) => Ok(selector.map(|selector|Selection{selector,threshold_mode,quality_levels,judge})),
    }
}
