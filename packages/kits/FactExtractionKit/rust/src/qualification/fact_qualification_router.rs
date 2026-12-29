use super::{
    FactQualificationDisposition, FactQualificationMode, FactQualificationPlan, FactQualificationPolicy,
    FactQualificationRequest, FactQualificationResult,
};
use crate::{FactExtractionError, FactShapeCatalog, FactSourceSpan};
use std::collections::{BTreeMap, BTreeSet};

pub struct FactQualificationRouter;
impl FactQualificationRouter {
    pub fn plan(request: &FactQualificationRequest,
        result: Result<FactQualificationResult, FactExtractionError>,
        policy: &FactQualificationPolicy) -> FactQualificationPlan {
        let fallback = |disposition, coverage_complete, value, reason: Option<&str>|
            FactQualificationPlan { disposition, extraction_request: Some(request.source.clone()),
                coverage_complete, qualification_result: value,
                policy_profile_id: policy.profile_id.clone(), reason: reason.map(str::to_owned) };
        let value = match result {
            Ok(value) => value,
            Err(_) => return fallback(if policy.mode == FactQualificationMode::Shadow {
                FactQualificationDisposition::Shadow } else { FactQualificationDisposition::Abstained },
                false, None, Some("provider_error")),
        };
        if value.input_identity != request.input_identity() || value.package_id != request.package_id
            || value.provider_recipe_id != request.provider_recipe_id
            || value.catalog_id != request.source.catalog_id
            || value.catalog_version != request.catalog_version
            || value.catalog_digest != request.catalog_digest {
            return fallback(if policy.mode == FactQualificationMode::Shadow || !policy.qualified_for_filtering {
                FactQualificationDisposition::Shadow } else { FactQualificationDisposition::Unsupported },
                false, Some(value), Some("identity_mismatch"));
        }
        let coverage = !value.truncated && covers(&value.covered_spans,
            &request.source.request.eligible_source_spans, &request.source.request.source_text);
        if policy.mode == FactQualificationMode::Shadow || !policy.qualified_for_filtering {
            return fallback(FactQualificationDisposition::Shadow, coverage, Some(value), None);
        }
        if !request.source.language_hint.as_deref().is_some_and(|language|
            policy.languages.iter().any(|supported| supported.eq_ignore_ascii_case(language))) {
            return fallback(FactQualificationDisposition::Unsupported, false, Some(value), Some("unsupported_language"));
        }
        if request.source.catalog_id != FactShapeCatalog::CATALOG_ID
            || request.catalog_version != FactShapeCatalog::VERSION
            || request.catalog_digest != FactShapeCatalog::DIGEST
            || !(0.0..=1.0).contains(&policy.negative_threshold)
            || !(0.0..=1.0).contains(&policy.positive_threshold)
            || policy.negative_threshold >= policy.positive_threshold {
            return fallback(FactQualificationDisposition::Unsupported, false, Some(value),
                Some("unqualified_catalog_or_policy"));
        }
        if !coverage { return fallback(FactQualificationDisposition::Partial, false, Some(value), Some("partial_coverage")); }
        let labels = request.labels();
        let expected: BTreeSet<_> = labels.iter().map(|label| label.id.as_str()).collect();
        let actual: BTreeSet<_> = value.scores.iter().map(|score| score.shape_id.as_str()).collect();
        if value.scores.iter().any(|score| !expected.contains(score.shape_id.as_str()))
            || actual.len() != value.scores.len() {
            return fallback(FactQualificationDisposition::Unsupported, false, Some(value), Some("unknown_or_duplicate_label"));
        }
        if labels.len() != request.source.shape_ids.len() || expected.len() != labels.len()
            || value.scores.len() != labels.len() || actual != expected
            || value.scores.iter().any(|score| !score.score.is_finite() || !(0.0..=1.0).contains(&score.score)) {
            return fallback(FactQualificationDisposition::Partial, false, Some(value), Some("partial_labels"));
        }
        let by_id: BTreeMap<_, _> = value.scores.iter().map(|score| (score.shape_id.as_str(), score.score)).collect();
        if labels.iter().any(|label| {
            let score = by_id[&label.id.as_str()];
            score > policy.negative_threshold && score < policy.positive_threshold
        }) {
            return fallback(FactQualificationDisposition::Abstained, true, Some(value), Some("ambiguous_scores"));
        }
        let positive: Vec<_> = labels.iter().filter(|label|
            by_id[&label.id.as_str()] >= policy.positive_threshold).map(|label| label.id.clone()).collect();
        if positive.is_empty() {
            return FactQualificationPlan { disposition: FactQualificationDisposition::Negative,
                extraction_request: None, coverage_complete: true, qualification_result: Some(value),
                policy_profile_id: policy.profile_id.clone(), reason: Some("filtered_negative".into()) };
        }
        let mut shaped = request.source.clone();
        shaped.shape_ids = positive;
        FactQualificationPlan { disposition: FactQualificationDisposition::Positive,
            extraction_request: Some(shaped), coverage_complete: true,
            qualification_result: Some(value), policy_profile_id: policy.profile_id.clone(), reason: None }
    }
}

fn covers(covered: &[FactSourceSpan], required: &[FactSourceSpan], text: &str) -> bool {
    fn axis(mut spans: Vec<(usize, usize)>, start: usize, end: usize) -> bool {
        spans.sort_unstable();
        let mut cursor = start;
        for (lower, upper) in spans {
            if upper <= cursor { continue; }
            if lower > cursor { break; }
            cursor = cursor.max(upper);
            if cursor >= end { return true; }
        }
        cursor >= end
    }
    let mut offsets: Vec<usize> = text.char_indices().map(|(index, _)| index).collect();
    offsets.push(text.len());
    let Some(base_scalar) = required.iter().map(|span| span.start).min() else { return false; };
    let base_byte = required.iter().map(|span| span.start_utf8_byte).min().unwrap_or(0);
    let valid = |span: &FactSourceSpan| span.end > span.start && span.start >= base_scalar
        && span.end - base_scalar < offsets.len()
        && span.start_utf8_byte == base_byte + offsets[span.start - base_scalar]
        && span.end_utf8_byte == base_byte + offsets[span.end - base_scalar];
    if covered.iter().any(|span| !valid(span))
        || required.iter().any(|span| !valid(span)) {
        return false;
    }
    required.iter().all(|span| axis(covered.iter().map(|part| (part.start, part.end)).collect(), span.start, span.end)
        && axis(covered.iter().map(|part| (part.start_utf8_byte, part.end_utf8_byte)).collect(),
            span.start_utf8_byte, span.end_utf8_byte))
}
