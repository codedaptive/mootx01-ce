//! `finish`: Shared validation tail: entity → dimension → value, in the precedence the tests pin
//! (pronoun before unregistered before value).

use crate::conflict_projection::{ConflictRuleRegistry, normalize};

use super::pronouns::PRONOUNS;
use super::{DecisionRejectReason, ExtractedDecision};

/// Shared validation tail: entity → dimension → value, in the precedence
/// the tests pin (pronoun before unregistered before value).
pub(super) fn finish(
    entity: &str,
    dimension_raw: &str,
    value: &str,
    replaces_id: Option<String>,
    registry: &ConflictRuleRegistry,
) -> Result<ExtractedDecision, DecisionRejectReason> {
    if entity.is_empty() || value.is_empty() {
        return Err(DecisionRejectReason::NoGrammarMatch);
    }
    if PRONOUNS.contains(&normalize::enum_token(entity).as_str()) {
        return Err(DecisionRejectReason::PronounEntity);
    }
    // Exact dimension lookup first; then the `decision:` namespace —
    // the grammar's forms say "Decision"/"Approved", so a bare
    // `launch_date` reaches `decision:launch_date` without the author
    // spelling the namespace. Both lookups are exact-match; nothing fuzzy.
    let dimension = normalize::dimension_key(dimension_raw);
    let rule = registry
        .rule_for_dimension(&dimension)
        .or_else(|| registry.rule_for_dimension(&format!("decision:{dimension}")));
    let Some(rule) = rule else {
        return Err(DecisionRejectReason::UnregisteredDimension);
    };
    let Some(normalized) = (rule.normalize)(value) else {
        return Err(DecisionRejectReason::ParseAmbiguous);
    };
    Ok(ExtractedDecision {
        entity: entity.to_string(),
        dimension: rule.dimension.to_string(),
        rule_id: rule.rule_id.to_string(),
        raw_value: value.to_string(),
        normalized_value: normalized,
        replaces_id,
        line: 0,
    })
}
