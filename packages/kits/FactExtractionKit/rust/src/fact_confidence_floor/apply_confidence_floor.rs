use super::BELOW_FLOOR_REASON;
use crate::{ShapedFactOutcome, ShapedFactResult};

/// `result` without its candidates whose confidence is below `floor`. Each
/// dropped canonical candidate appends `<template>:below_floor` (its payload's
/// template, else its shape id) to the rejected reasons, in candidate order.
/// A result whose every candidate was dropped becomes `Rejected`; a partial or
/// other outcome is kept. A candidate at the floor is kept. A candidate the
/// Jev judge decided (`judge_source == Jev`) already passed its group's cut
/// and is kept whatever the floor. The response's candidates parallel the
/// canonical ones and are kept or dropped with them.
pub fn apply_confidence_floor(floor: f64, result: &ShapedFactResult) -> ShapedFactResult {
    // `>=` is false for NaN, so a non-finite confidence is dropped, as in Swift.
    let keep: Vec<bool> = result.canonical_candidates.iter()
        .map(|c| c.judge_source == crate::FactJudgeSource::Jev || c.candidate.confidence >= floor)
        .collect();
    if keep.iter().all(|kept| *kept) {
        return result.clone();
    }
    let mut out = result.clone();
    let dropped = result
        .canonical_candidates
        .iter()
        .zip(&keep)
        .filter(|(_, kept)| !**kept)
        .map(|(c, _)| {
            let name = c.canonical_value.template_payload.as_ref().map(|p| p.template.clone())
                .unwrap_or_else(|| c.canonical_value.shape_id.clone());
            format!("{name}:{BELOW_FLOOR_REASON}")
        });
    out.rejected_reasons.extend(dropped);
    out.canonical_candidates = result.canonical_candidates.iter().zip(&keep)
        .filter(|(_, kept)| **kept).map(|(c, _)| c.clone()).collect();
    // A shaped result's response lists the same candidates in the same order;
    // should a producer ever list them otherwise, the response keeps its own
    // confidence rule.
    out.response.candidates = if result.response.candidates.len() == keep.len() {
        result.response.candidates.iter().zip(&keep).filter(|(_, kept)| **kept).map(|(c, _)| c.clone()).collect()
    } else {
        result.response.candidates.iter().filter(|c| c.confidence >= floor).cloned().collect()
    };
    if out.canonical_candidates.is_empty() && out.outcome == ShapedFactOutcome::CompleteWithResults {
        out.outcome = ShapedFactOutcome::Rejected;
    }
    out
}
