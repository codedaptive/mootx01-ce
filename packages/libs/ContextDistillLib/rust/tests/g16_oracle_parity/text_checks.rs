//! Per-case checks for the text sections: the enrichment split, the token estimate,
//! normalized terms, shape and Python whitespace tokens.

use super::support::{chars_of, compare, compare_fields, input_str};

use context_distill_lib::digest::{estimate_tokens, split_enrichment};
use context_distill_lib::python_text::{py_split, py_strip};
use context_distill_lib::shape::classify_record;
use context_distill_lib::terms::normalized_terms;
use serde_json::{json, Value};

/// split_enrichment: the body and the trailer returned by `digest::split_enrichment`.
pub(super) fn check_split_enrichment(case: &Value) -> Result<(), String> {
    let (body, trailer) = split_enrichment(input_str(case));
    compare(json!({"body": body, "trailer": trailer}), &case["expected"])
}

/// estimate_tokens: the advisory token count from `digest::estimate_tokens`.
pub(super) fn check_estimate_tokens(case: &Value) -> Result<(), String> {
    compare(json!(estimate_tokens(input_str(case))), &case["expected"])
}

/// normalized_terms: `terms::normalized_terms` returns the stemmed term list in order.
pub(super) fn check_normalized_terms(case: &Value) -> Result<(), String> {
    compare(json!(normalized_terms(input_str(case))), &case["expected"])
}

/// shape: `shape::classify_record` compared field by field. The oracle's `as_dict()` has exactly
/// these five keys.
pub(super) fn check_shape(case: &Value) -> Result<(), String> {
    let decision = classify_record(input_str(case));
    let got = json!({
        "primary": decision.primary,
        "labels": decision.labels,
        "scores": decision.scores,
        "features": decision.features,
        "confidence_margin": decision.confidence_margin,
    });
    compare_fields(
        &got,
        &case["expected"],
        &["primary", "labels", "confidence_margin", "scores", "features"],
    )
}

/// py_whitespace_tokens: maximal runs of non-whitespace (`py_split`) and `py_strip`.
///
/// This section has no separate oracle for the learned-compression tokenizer. Its expectations
/// are Python str.split() and str.strip() semantics, as gen_g16_vectors.py `whitespace_case`
/// states, and that is what these checks compare against.
pub(super) fn check_whitespace_tokens(case: &Value) -> Result<(), String> {
    let chars = chars_of(input_str(case));
    let base = chars.as_ptr() as usize;
    let spans: Vec<Value> = py_split(&chars)
        .iter()
        .map(|token| {
            // py_split returns sub-slices of `chars`, so the code-point start is the address
            // distance from the start of `chars`, divided by the size of one char.
            let distance = (token.as_ptr() as usize)
                .checked_sub(base)
                .expect("py_split returns sub-slices of its input");
            let start = distance / std::mem::size_of::<char>();
            json!({
                "start": start,
                "end": start + token.len(),
                "text": token.iter().collect::<String>(),
            })
        })
        .collect();
    let stripped: String = py_strip(&chars).iter().collect();
    compare_fields(
        &json!({"spans": spans, "stripped": stripped}),
        &case["expected"],
        &["spans", "stripped"],
    )
}
