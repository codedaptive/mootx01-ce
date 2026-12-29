use super::FactTemplateSourceSpan;
use crate::FactExtractionError;

/// A selector with one model that lists each span on its own (the standalone
/// Arctic selector, and test selectors): one pass, and the route is every
/// span's list in span order. Every such selector is a `FactTemplateSelector`.
/// Swift: `FactSpanListSelector`.
pub trait FactSpanListSelector: Send + Sync {
    fn split(
        &self,
        text: &str,
        maximum_content_tokens: usize,
    ) -> Result<Vec<FactTemplateSourceSpan>, FactExtractionError>;
    /// The span's list: at most one entry per template and variant, ordered
    /// by descending confidence, then template name, then variant name
    /// (`ordered_findings`). An empty list routes the span nowhere.
    fn find(&self, text: &str) -> Result<Vec<crate::FactTemplateFinding>, FactExtractionError>;
}
