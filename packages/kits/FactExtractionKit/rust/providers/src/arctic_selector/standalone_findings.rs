use super::arctic_findings;
use fact_extraction_kit::{FactExtractionError, FactTemplateFinding};
use std::collections::BTreeMap;

pub(crate) fn standalone_findings(
    categories: &BTreeMap<String, f64>,
    variants: &BTreeMap<String, BTreeMap<String, f64>>,
    threshold: Option<f64>,
    top_k: Option<usize>,
) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
    arctic_findings(categories, variants, threshold.unwrap_or(0.5), top_k)
}

#[cfg(test)]
#[path = "standalone_findings_tests.rs"]
mod tests;
