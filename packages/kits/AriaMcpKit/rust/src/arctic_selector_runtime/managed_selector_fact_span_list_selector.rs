use super::ManagedSelector;
use fact_extraction_kit::{FactExtractionError, FactSpanListSelector, FactTemplateFinding, FactTemplateSourceSpan};

impl FactSpanListSelector for ManagedSelector {
    fn split(
        &self,
        text: &str,
        maximum_content_tokens: usize,
    ) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError> {
        self.policy.split(text, maximum_content_tokens)
    }
    fn find(&self, text: &str) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        self.find_on(&*super::super::manager(), text)
    }
}
