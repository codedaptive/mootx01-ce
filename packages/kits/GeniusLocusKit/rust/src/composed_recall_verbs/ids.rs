// Member-id helpers the verbs share: every member id once, and ids kept once.

use std::collections::HashSet;

use crate::composed_recall_operators::ComposedUnit;

/// Every member id of `units`, each once (case-insensitively), in unit then
/// member order.
pub(super) fn member_ids(units: &[ComposedUnit]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut ids = Vec::new();
    for unit in units {
        for member in &unit.members {
            if seen.insert(member.id.to_lowercase()) {
                ids.push(member.id.clone());
            }
        }
    }
    ids
}

/// `ids` with each id kept once (case-insensitively), at its first
/// occurrence.
pub(super) fn distinct_ids(ids: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    ids.iter().filter(|id| seen.insert(id.to_lowercase())).cloned().collect()
}
