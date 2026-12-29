use fact_extraction_kit_providers::gliclass_runtime::load_prompt_tokenizer;
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    sync::OnceLock,
};

fn conformance() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Tests/Conformance")
}
pub(crate) fn vector(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(conformance().join(name)).unwrap()).unwrap()
}
pub(crate) fn tokenizer() -> tokenizers::Tokenizer {
    static TOKENIZER: OnceLock<tokenizers::Tokenizer> = OnceLock::new();
    TOKENIZER.get_or_init(|| load_prompt_tokenizer(&conformance().join("gliclass_tokenizer_v1.json")).unwrap()).clone()
}
pub(crate) fn metaspace_tokenizer() -> tokenizers::Tokenizer {
    load_prompt_tokenizer(&conformance().join("gliclass_metaspace_tokenizer_v1.json")).unwrap()
}
pub(crate) fn strings(value: &Value) -> Vec<String> {
    serde_json::from_value(value.clone()).unwrap()
}
pub(crate) fn u32s(value: &Value) -> Vec<u32> {
    serde_json::from_value(value.clone()).unwrap()
}
