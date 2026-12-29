//! The standalone Arctic package's list for one span, under its manifest policy.
use fact_extraction_kit::{ordered_findings, FactExtractionError, FactTemplateFinding};
use std::collections::BTreeMap;

/// The standalone Arctic package's list for one span, under its manifest
/// policy: templates whose category probability is at least `threshold` are
/// ranked by probability, highest first, ties by template name; the first
/// `top_k` are kept (all of them when `None`). A kept template without a
/// variant head is one entry; a kept template with one yields an entry per
/// variant at or above `threshold`, and none when no variant reaches it.
/// Every entry's confidence is its template's category probability; the list
/// is in list order (`ordered_findings`). The finders have no top-k; this
/// policy belongs to the standalone package's manifest. Swift:
/// `ArcticSelectorManifest.findings`; shared vector
/// `Tests/Conformance/arctic_selector_policy_v1.json`.
///
/// Errors (`InvalidRequest`) when `threshold` is not a probability, `top_k` is
/// `Some(0)`, a variant head names a template without a category score, or a
/// probability is not finite in 0..=1.
pub fn arctic_findings(
    categories: &BTreeMap<String, f64>,
    variants: &BTreeMap<String, BTreeMap<String, f64>>,
    threshold: f64,
    top_k: Option<usize>,
) -> Result<Vec<FactTemplateFinding>, FactExtractionError> {
    let probability = |v: &f64| v.is_finite() && (0.0..=1.0).contains(v);
    if !probability(&threshold)
        || top_k == Some(0)
        || !categories.values().all(probability)
        || !variants.iter().all(|(t, scores)| categories.contains_key(t) && scores.values().all(probability))
    {
        return Err(FactExtractionError::InvalidRequest("selector category contract mismatch".into()));
    }
    let mut ranked: Vec<(&String, f64)> = categories.iter().filter(|(_, p)| **p >= threshold).map(|(k, p)| (k, *p)).collect();
    // Probabilities are finite (checked above), so `total_cmp` is the numeric order.
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let mut listed = Vec::new();
    for (template, confidence) in ranked.into_iter().take(top_k.unwrap_or(usize::MAX)) {
        match variants.get(template) {
            Some(scores) => listed.extend(scores.iter().filter(|(_, q)| **q >= threshold).map(|(variant, _)| {
                FactTemplateFinding { template: template.clone(), variant: Some(variant.clone()), confidence }
            })),
            None => listed.push(FactTemplateFinding { template: template.clone(), variant: None, confidence }),
        }
    }
    Ok(ordered_findings(listed))
}
