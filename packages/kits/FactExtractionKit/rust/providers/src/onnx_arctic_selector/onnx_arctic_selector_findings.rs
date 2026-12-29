use super::OnnxArcticSelector;
use crate::arctic_selector::standalone_findings;
use fact_extraction_kit::{FactExtractionError, FactTemplateFinding};
use std::collections::BTreeMap;

impl OnnxArcticSelector {
    pub fn findings(
        &self,
        categories: &BTreeMap<String, f64>,
        variants: &BTreeMap<String, BTreeMap<String, f64>>,
    ) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
        standalone_findings(categories, variants, self.threshold, self.top_k)
    }
}
