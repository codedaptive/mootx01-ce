use std::{path::Path,sync::Arc};
use fact_extraction_kit::FactExtractor;
use model_runtime_kit::RuntimeFailure;
use super::native_extractor::native_extractor;

pub fn tiny_extractor(onnx_asset:&Path,tokenizer:&Path,version:&str,
    owner_id:String)->Result<Arc<dyn FactExtractor>,RuntimeFailure> {
    native_extractor(onnx_asset,tokenizer,version,owner_id,16,None,None,None)
}
