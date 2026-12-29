use std::{path::Path,sync::Arc};
use fact_extraction_kit::FactExtractor;
use model_runtime_kit::RuntimeFailure;
use super::native_package_extractor_selected;

/// Resolve the provider-owned manifest before choosing a native architecture.
/// Explicit packages never fall back to a different model or legacy settings.
pub fn native_package_extractor(package_path:&Path,owner_id:String)
    ->Result<Arc<dyn FactExtractor>,RuntimeFailure> {
    native_package_extractor_selected(package_path,owner_id,None,None,&Default::default(),None,None,None)
}
