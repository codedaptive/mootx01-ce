use fact_extraction_kit::{FactExtractionError, FactExtractor, FactExtractorModelSpec, FactShapeCapability, ShapedFactExtractor,
    ShapedFactRequest, ShapedFactResult};
use std::sync::Arc;

use super::TinyFactTemplateAdapter;
use crate::RuntimeFactExtractor;

/// Dual-interface adapter used by the product runtime: the `FactExtractor::extract`
/// interface keeps its behavior, while shaped callers route prompts through the
/// same manager-owned Tiny runtime package.
pub struct RuntimeTinyFactExtractor {pub(super) execution_identity:Option<String>,
    pub(super) spec: FactExtractorModelSpec,
    pub(super) shaped: TinyFactTemplateAdapter,
}

impl RuntimeTinyFactExtractor {
    pub fn new(runtime: Arc<RuntimeFactExtractor>) -> Self {
        let generate_runtime=Arc::clone(&runtime);
        let mut spec=runtime.spec().clone();spec.schema_version="typed-kgfacts-tiny-v10".into();
        let shaped=TinyFactTemplateAdapter::new(spec.clone(),move |prompt,budget|
            generate_runtime.generate_prompt(prompt,budget));
        Self {spec,shaped,execution_identity:runtime.execution_identity()}
    }
}

impl ShapedFactExtractor for RuntimeTinyFactExtractor {
    fn shape_capabilities(&self)->Vec<FactShapeCapability> { self.shaped.shape_capabilities() }
    fn extract_shaped(&self,request:&ShapedFactRequest)->Result<ShapedFactResult,FactExtractionError> {
        self.shaped.extract_shaped(request)
    }
}
