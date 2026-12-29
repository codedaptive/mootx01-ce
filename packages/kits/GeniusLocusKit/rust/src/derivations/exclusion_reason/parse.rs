// parse.rs: parses a qualified-exclusion reason.

use std::collections::BTreeMap;

use crate::derivations::{received_json, DerivationCoverage};

use super::clauses::{clauses, is_digest};
use super::{QualifiedReason, EXCLUSIONS_V1, EXCLUSIONS_V2, ROUTING_V3};

/// Parses a reason, or None when it is not this grammar.
pub(crate) fn parse(reason: &str) -> Option<QualifiedReason> {
    if let Some(body) = reason.strip_prefix(ROUTING_V3) {
        let (exclusions, selections): (Option<String>, BTreeMap<String, DerivationCoverage>) =
            received_json::from_slice(body.as_bytes()).ok()?;
        if selections.is_empty() || !selections.keys().all(|key| is_digest(key)) { return None; }
        // The inner reason is the v2 form or nothing; never v1, never routing again.
        let exclusions = match exclusions {
            None => None,
            Some(inner) => Some(clauses(inner.strip_prefix(EXCLUSIONS_V2)?, true)?),
        };
        return Some(QualifiedReason::Routing { exclusions, selections });
    }
    if let Some(body) = reason.strip_prefix(EXCLUSIONS_V2) { return clauses(body, true).map(QualifiedReason::Exclusions); }
    if let Some(body) = reason.strip_prefix(EXCLUSIONS_V1) { return clauses(body, false).map(QualifiedReason::Exclusions); }
    None
}
