//! `nuextract_method_order`: NuExtract templates ranked for a record shape.

use super::shape_decision::ShapeDecision;

/// Rank NuExtract templates for a record from its shape.
///
/// Harness-facing: these orderings are consumed by the benchmark harness,
/// not by production code. Direct port of Python's
/// `nuextract_method_order(decision: ShapeDecision) -> tuple[str, ...]`.
pub fn nuextract_method_order(decision: &ShapeDecision) -> Vec<&'static str> {
    if decision.labels.contains(&"timeline".to_string()) {
        return vec!["timeline", "documentary", "conversation", "compact"];
    }
    // documentary_score = max of timeline, outline, entity_dense, prose scores
    let documentary_score = *[
        decision.scores.get("timeline").copied().unwrap_or(0),
        decision.scores.get("outline").copied().unwrap_or(0),
        decision.scores.get("entity_dense").copied().unwrap_or(0),
        decision.scores.get("prose").copied().unwrap_or(0),
    ]
    .iter()
    .max()
    .unwrap();
    let dialogue_score = decision.scores.get("dialogue").copied().unwrap_or(0);

    let first_two: [&str; 2] = if dialogue_score > documentary_score {
        ["conversation", "documentary"]
    } else {
        ["documentary", "conversation"]
    };
    vec![first_two[0], first_two[1], "compact"]
}
