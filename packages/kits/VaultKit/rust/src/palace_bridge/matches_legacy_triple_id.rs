use std::collections::HashSet;

use super::kg_triple_signature::kg_triple_signature;

/// Whether an incoming triple with no source key matches a legacy stored fact
/// (from `legacy_kg_signatures`) anchored on the triple's own id. A keyed
/// triple never matches by its id.
pub(super) fn matches_legacy_triple_id(
    legacy: &HashSet<String>,
    subject: &str,
    predicate: &str,
    object: &str,
    triple_id: &str,
    source_key: &str,
) -> bool {
    source_key.is_empty() && legacy.contains(&kg_triple_signature(subject, predicate, object, triple_id))
}

#[cfg(test)]
#[path = "matches_legacy_triple_id_tests.rs"]
mod tests;
