//! Set algebra on id lists: distinct, union and intersection, each case-insensitive.

use std::collections::HashSet;

// MARK: - Set algebra on id lists

/// `ids` with each id once (case-insensitively), at its first occurrence.
pub(super) fn distinct(ids: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    ids.iter().filter(|id| seen.insert(id.to_lowercase())).cloned().collect()
}

/// `a` then the ids of `b` not in `a`, each once (case-insensitively).
pub(super) fn union(a: &[String], b: &[String]) -> Vec<String> {
    let joined: Vec<String> = a.iter().chain(b.iter()).cloned().collect();
    distinct(&joined)
}

/// The ids of `a` that `b` holds (case-insensitively), in `a`'s order.
pub(super) fn intersection(a: &[String], b: &[String]) -> Vec<String> {
    let held: HashSet<String> = b.iter().map(|id| id.to_lowercase()).collect();
    distinct(a).into_iter().filter(|id| held.contains(&id.to_lowercase())).collect()
}
