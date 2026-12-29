use super::SelectorPolicy;
use fact_extraction_kit::{FactExtractionError, FactSpanListSelector, FactTemplateFinding, FactTemplateSourceSpan};
use fact_extraction_kit_providers::OnnxArcticSelector;
use std::collections::BTreeMap;

impl SelectorPolicy for OnnxArcticSelector {
    fn check_source_window(&self, text: &str) -> Result<(), FactExtractionError> {
        OnnxArcticSelector::check_source_window(self, text)
    }

    fn findings(
        &self,
        categories: &BTreeMap<String, f64>,
        variants: &BTreeMap<String, BTreeMap<String, f64>>,
    ) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        OnnxArcticSelector::findings(self, categories, variants)
    }

    fn split(&self, text: &str, maximum_content_tokens: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        FactSpanListSelector::split(self, text, maximum_content_tokens)
    }
}
