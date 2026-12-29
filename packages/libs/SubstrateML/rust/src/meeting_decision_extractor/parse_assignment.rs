//! `parse_assignment`: Parse ` <entity>.<dimension> = <value>` (forms 1 and 3).

use crate::conflict_projection::ConflictRuleRegistry;

use super::finish::finish;
use super::{DecisionRejectReason, ExtractedDecision};

/// Parse ` <entity>.<dimension> = <value>` (forms 1 and 3).
pub(super) fn parse_assignment(
    assignment: &str,
    replaces_id: Option<String>,
    registry: &ConflictRuleRegistry,
) -> Result<ExtractedDecision, DecisionRejectReason> {
    let Some(equals) = assignment.find('=') else {
        return Err(DecisionRejectReason::NoGrammarMatch);
    };
    let lhs = assignment[..equals].trim();
    let value = assignment[equals + 1..].trim();
    // Entity may itself contain dots (scoped ids); the DIMENSION is the
    // last dot component.
    let Some(last_dot) = lhs.rfind('.') else {
        return Err(DecisionRejectReason::NoGrammarMatch);
    };
    if last_dot == 0 {
        return Err(DecisionRejectReason::NoGrammarMatch);
    }
    let entity = lhs[..last_dot].trim();
    let dimension_raw = &lhs[last_dot + 1..];
    finish(entity, dimension_raw, value, replaces_id, registry)
}
