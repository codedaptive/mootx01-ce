use crate::arctic_selector::{split_source, standalone_findings, validate_policy, WordPieceIds};
use crate::onnx_arctic_selector::check_selector_source_window;
use fact_extraction_kit::{FactExtractionError, FactTemplateFinding, FactTemplateSourceSpan};
use std::collections::BTreeMap;
use std::path::Path;

pub struct StandaloneSelectorStandIn {
    threshold: Option<f64>,
    top_k: Option<usize>,
    ids: WordPieceIds,
}

impl StandaloneSelectorStandIn {
    pub fn new(vocab: &Path, threshold: Option<f64>, top_k: Option<usize>) -> Result<Self, String> {
        validate_policy(threshold, top_k)?;
        Ok(Self { threshold, top_k, ids: WordPieceIds::load(vocab)? })
    }

    pub fn check_source_window(&self, text: &str) -> Result<(), FactExtractionError> {
        check_selector_source_window(&self.ids, text)
    }

    pub fn findings(
        &self,
        categories: &BTreeMap<String, f64>,
        variants: &BTreeMap<String, BTreeMap<String, f64>>,
    ) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        standalone_findings(categories, variants, self.threshold, self.top_k)
    }

    pub fn split(&self, text: &str, maximum_content_tokens: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        split_source(self.ids.tokenizer(), text, maximum_content_tokens).map_err(FactExtractionError::InvalidRequest)
    }
}

#[cfg(test)]
#[path = "standalone_selector_stand_in_tests.rs"]
mod tests;
