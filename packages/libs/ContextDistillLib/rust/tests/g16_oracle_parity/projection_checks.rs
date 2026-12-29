//! Per-case checks bound to `distiller::project_intent_trailer`: the projected trailer
//! and the source-anchoring decision.

use super::support::{chars_of, compare_fields};

use context_distill_lib::distiller::project_intent_trailer;
use serde_json::{json, Value};

/// trailer and entity_non_name: `project_intent_trailer` returns the projected trailer and the
/// accepted/rejected details. Both are compared whole, so a differing field, raw string, value
/// or reason is named in the message.
pub(super) fn check_projection(case: &Value) -> Result<(), String> {
    let source = chars_of(
        case["input"]["source"]
            .as_str()
            .expect("input.source is a string"),
    );
    let trailer = case["input"]["trailer"]
        .as_str()
        .expect("input.trailer is a string");
    let (projected, details) = project_intent_trailer(&source, trailer);
    compare_fields(
        &json!({"projected_trailer": projected, "details": Value::Object(details)}),
        &case["expected"],
        &["projected_trailer", "details"],
    )
}

/// source_occurrences, bound to the anchoring decision only.
///
/// The oracle's occurrence spans are not observable: the Rust finder (distiller/source_occurrences.rs
/// `source_occurrences`) is private, and project_intent_trailer returns only accept/reject
/// decisions. The occurrence test in project_intent_trailer runs before the label's own check,
/// so the reason "not-source-anchored" appears exactly when the source has no occurrence of the
/// value. "quantity" is a supported label with no check that can reject earlier.
pub(super) fn check_source_occurrences(case: &Value) -> Result<(), String> {
    let source = chars_of(
        case["input"]["source"]
            .as_str()
            .expect("input.source is a string"),
    );
    let value = case["input"]["value"]
        .as_str()
        .expect("input.value is a string");
    let trailer = format!("(*[ quantity: {value} ]*)");
    let (_, details) = project_intent_trailer(&source, &trailer);
    let details = Value::Object(details);
    let anchored = !details["rejected"]
        .as_array()
        .expect("rejected is an array")
        .iter()
        .any(|item| item["reason"] == "not-source-anchored");
    let want_anchored = !case["expected"]
        .as_array()
        .expect("expected is an array")
        .is_empty();
    if anchored == want_anchored {
        Ok(())
    } else {
        Err(format!("anchored in source: want {want_anchored} got {anchored}"))
    }
}
