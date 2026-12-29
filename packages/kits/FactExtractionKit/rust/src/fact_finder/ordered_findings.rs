use super::FactTemplateFinding;

/// List order: descending confidence, then template name, then variant name
/// (`None` first). Confidences are finite, so `total_cmp` is the numeric order.
/// Swift: `FactFinderList.ordered`.
pub fn ordered_findings(mut findings: Vec<FactTemplateFinding>) -> Vec<FactTemplateFinding> {
    findings.sort_by(|a, b| {
        b.confidence
            .total_cmp(&a.confidence)
            .then_with(|| a.template.cmp(&b.template))
            .then_with(|| a.variant.cmp(&b.variant))
    });
    findings
}
