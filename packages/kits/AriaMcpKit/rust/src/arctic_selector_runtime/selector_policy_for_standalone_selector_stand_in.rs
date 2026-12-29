use super::SelectorPolicy;
use fact_extraction_kit::{FactExtractionError, FactTemplateFinding, FactTemplateSourceSpan};
use fact_extraction_kit_providers::test_support::StandaloneSelectorStandIn;
use std::collections::BTreeMap;

impl SelectorPolicy for StandaloneSelectorStandIn {
    fn check_source_window(&self, text: &str) -> Result<(), FactExtractionError> {
        StandaloneSelectorStandIn::check_source_window(self, text)
    }

    fn findings(
        &self,
        categories: &BTreeMap<String, f64>,
        variants: &BTreeMap<String, BTreeMap<String, f64>>,
    ) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        StandaloneSelectorStandIn::findings(self, categories, variants)
    }

    fn split(&self, text: &str, maximum_content_tokens: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        StandaloneSelectorStandIn::split(self, text, maximum_content_tokens)
    }
}
