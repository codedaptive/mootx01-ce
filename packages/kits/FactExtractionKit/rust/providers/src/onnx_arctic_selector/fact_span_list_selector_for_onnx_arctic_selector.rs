use super::selector_failure::selector_failure;
use super::OnnxArcticSelector;
use crate::arctic_selector::{split_heads, split_source};
use fact_extraction_kit::{FactExtractionError, FactSpanListSelector, FactTemplateFinding, FactTemplateSourceSpan};

impl FactSpanListSelector for OnnxArcticSelector {
    fn split(&self, text: &str, maximum_content_tokens: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        split_source(self.tokenizer.tokenizer(), text, maximum_content_tokens).map_err(FactExtractionError::InvalidRequest)
    }

    fn find(&self, text: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        self.check_source_window(text)?;
        let (categories, variants) = split_heads(self.score_heads(text).map_err(selector_failure)?)?;
        self.findings(&categories, &variants)
    }
}
