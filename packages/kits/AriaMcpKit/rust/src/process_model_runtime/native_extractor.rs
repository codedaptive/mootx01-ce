use std::{path::Path,sync::Arc};
use fact_extraction_kit::{FactExtractionObserver,FactExtractor,FactExtractorKind,FactExtractorModelSpec};
use fact_extraction_kit_providers::{OnnxTinyPackage,RuntimeFactExtractor};
use model_runtime_kit::RuntimeFailure;
use super::{manager,require_fits_budget,verify_installed_record};
use super::selection::Selection;
#[cfg(feature="arctic-selector")]
use super::arctic_selector_runtime;

pub(super) fn native_extractor(onnx_asset:&Path,tokenizer:&Path,version:&str,
    owner_id:String,maximum_facts_per_source:usize,selection:Option<Selection<'_>>,
    observer:Option<Arc<dyn FactExtractionObserver>>,
    jev:Option<fact_extraction_kit_providers::JevJudgeSetup>)->Result<Arc<dyn FactExtractor>,RuntimeFailure> {
    let directories=[Some(onnx_asset),selection.map(|s|s.selector),selection.and_then(|s|s.judge)];
    for directory in directories.into_iter().flatten() {
        verify_installed_record(directory).map_err(|reason| {
            eprintln!("AriaResident: installed model package refused: {reason}");
            RuntimeFailure::AssetMismatch
        })?;
    }
    let descriptor=OnnxTinyPackage::descriptor(onnx_asset,version)?;
    let package_tokenizer=descriptor.assets.iter().find(|a|a.name=="tokenizer.json").map(|a|Path::new(&a.path));
    if package_tokenizer!=Some(tokenizer) {return Err(RuntimeFailure::AssetMismatch);}
    require_fits_budget(&descriptor)?;
    let spec=FactExtractorModelSpec {
        provider_id:"nuextract-onnx-worker".into(),
        model_id:"numind/NuExtract-1.5-tiny".into(),
        model_version:version.into(),schema_version:"kgfact-extraction-v1".into(),
        extractor_kind:FactExtractorKind::SpecializedModel,
        maximum_input_characters:12_000,maximum_facts_per_source,
    };
    let runtime=Arc::new(RuntimeFactExtractor::new(spec.clone(),manager(),descriptor,owner_id.clone(),0));
    if let Some(selection)=selection {
        #[cfg(feature="arctic-selector")]
        return arctic_selector_runtime::selected_extractor(runtime,spec,selection.selector,selection.threshold_mode,
            selection.quality_levels,selection.judge,owner_id,observer,jev);
        #[cfg(not(feature="arctic-selector"))]
        {let _=(selection,observer,jev); return Err(RuntimeFailure::UnsupportedPackage);}
    }
    Ok(Arc::new(fact_extraction_kit_providers::RuntimeTinyFactExtractor::new(runtime)))
}
