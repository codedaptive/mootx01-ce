use fact_extraction_kit::{FactExtractionError, FactTemplateFinding, FactTemplateSourceSpan};
use std::collections::BTreeMap;

pub(super) trait SelectorPolicy: Send + Sync {
    fn check_source_window(&self, text: &str) -> Result<(), FactExtractionError>;
    fn findings(
        &self,
        categories: &BTreeMap<String, f64>,
        variants: &BTreeMap<String, BTreeMap<String, f64>>,
    ) -> Result<Vec<FactTemplateFinding>, FactExtractionError>;
    fn split(&self, text: &str, maximum_content_tokens: usize) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError>;
}

#[cfg(test)]
#[path = "selector_policy_tests.rs"]
mod tests;
