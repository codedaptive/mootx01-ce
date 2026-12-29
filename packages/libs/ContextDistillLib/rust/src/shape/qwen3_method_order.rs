//! `qwen3_method_order`: Qwen3 framings ranked for a record shape.

use super::shape_decision::ShapeDecision;

/// Rank Qwen3 framings for a record from its shape.
///
/// Harness-facing. Direct port of Python's
/// `qwen3_method_order(decision: ShapeDecision) -> tuple[str, ...]`.
pub fn qwen3_method_order(decision: &ShapeDecision) -> Vec<&'static str> {
    let repetitive = ["dialogue", "timeline", "outline", "hybrid"]
        .iter()
        .any(|&l| decision.labels.contains(&l.to_string()));

    let first_two: [&str; 2] = if repetitive {
        ["reframed", "standard"]
    } else {
        ["standard", "reframed"]
    };

    let dialogue_score = decision.scores.get("dialogue").copied().unwrap_or(0);
    let outline_score = decision.scores.get("outline").copied().unwrap_or(0);

    if decision.labels.contains(&"dialogue".to_string()) && dialogue_score > outline_score {
        vec![first_two[0], "dialogue_facts", first_two[1], "json_chunks"]
    } else {
        vec![first_two[0], first_two[1], "json_chunks"]
    }
}
