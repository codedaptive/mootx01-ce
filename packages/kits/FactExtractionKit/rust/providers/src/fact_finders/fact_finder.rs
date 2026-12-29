//! `FactFinder`: one finder of a finder package.
use super::FactFinderVariant;
use fact_extraction_kit::FactRouterGroup;
use model_runtime_kit::RuntimeLabel;
use std::collections::BTreeMap;

/// One finder: its labels, their prompt texts, its variants and its router.
/// Swift: `FactFinderPackage.Finder`.
#[derive(Clone, Debug)]
pub struct FactFinder {
    /// `factoid` or `fact`, the shape of every template it names.
    pub name: String,
    /// Canonical (sorted) order; the GLiClass prompt uses this order.
    pub labels: Vec<String>,
    pub label_texts: BTreeMap<String, String>,
    /// In the router config's order.
    pub variants: Vec<FactFinderVariant>,
    pub router: FactRouterGroup,
}

impl FactFinder {
    /// The GLiClass prompt labels in canonical order; the id is the template.
    pub fn gliclass_labels(&self) -> Vec<RuntimeLabel> {
        self.labels.iter().map(|l| RuntimeLabel { id: l.clone(), text: self.label_texts[l].clone() }).collect()
    }
}
