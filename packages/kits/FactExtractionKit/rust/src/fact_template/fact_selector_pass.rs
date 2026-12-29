/// What one selector pass produced for a record: per span, one model's
/// calibrated probability per label (the finder router), or per span its list
/// (a span-list selector). Swift: `FactSelectorPass`.
#[derive(Debug, Clone, PartialEq)]
pub enum FactSelectorPass {
    Probabilities(Vec<std::collections::BTreeMap<String, f64>>),
    Lists(Vec<Vec<crate::FactTemplateFinding>>),
}
