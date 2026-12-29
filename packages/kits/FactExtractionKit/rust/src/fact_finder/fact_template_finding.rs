use crate::FactTemplateSelection;

/// One routed entry's template and confidence: a template a span is routed
/// to, and the confidence that routed it. Swift: `FactTemplateFinding`.
#[derive(Debug, Clone, PartialEq)]
pub struct FactTemplateFinding {
    pub template: String,
    /// Always `None` for the finder router, whose library is flattened; the
    /// standalone Arctic selector names a variant when its template has
    /// variant heads.
    pub variant: Option<String>,
    /// The probability that routed the entry, finite in 0..=1: the trusted
    /// variant's best probability for the template under the finder router,
    /// the template's category probability under the standalone Arctic
    /// selector.
    pub confidence: f64,
}

impl FactTemplateFinding {
    /// The template (and variant) the extractor renders for this entry.
    pub fn selection(&self) -> FactTemplateSelection {
        FactTemplateSelection { template: self.template.clone(), variant: self.variant.clone() }
    }
}
