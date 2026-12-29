//! Distinct and covering answer-atom ids.

use std::collections::HashSet;
use super::intent_atom::IntentAtom;
use super::intent_relevance::intent_relevance;
use super::normalized_atom_text::normalized_atom_text;

/// Return distinct (non-duplicate) answer atom IDs in order.
///
/// Mirrors Python `_distinct_answer_ids(atoms, answer_ids)`.
fn distinct_answer_ids(atoms: &[IntentAtom], answer_ids: &[usize]) -> Vec<usize> {
    let mut seen: HashSet<String> = HashSet::new();
    let mut distinct: Vec<usize> = Vec::new();
    for &atom_id in answer_ids {
        if atom_id >= atoms.len() { continue; }
        let normalized = normalized_atom_text(&atoms[atom_id]);
        if seen.insert(normalized) {
            distinct.push(atom_id);
        }
    }
    distinct
}

/// Return the set of answer atom IDs that provide topical coverage.
///
/// Mirrors Python `_answer_coverage_ids(atoms, answer_ids)`.
pub(super) fn answer_coverage_ids(atoms: &[IntentAtom], answer_ids: &[usize]) -> HashSet<usize> {
    let distinct_ids = distinct_answer_ids(atoms, answer_ids);
    let candidates: Vec<usize> = distinct_ids.iter()
        .filter(|&&id| id < atoms.len() && atoms[id].kind != "answer-heading")
        .copied()
        .collect();
    if candidates.is_empty() {
        return HashSet::new();
    }
    // Max by (intent_relevance, -start).
    let best = *candidates.iter().max_by_key(|&&id| {
        (intent_relevance(&atoms[id]), -(atoms[id].start as i64))
    }).unwrap();
    let mut covered: HashSet<usize> = HashSet::from([best]);

    // All list items (distinct).
    for &id in &distinct_ids {
        if id < atoms.len() && atoms[id].kind == "answer-list-item" {
            covered.insert(id);
        }
    }

    // Heading children: for each answer-heading, pick the best non-heading
    // child under that heading.
    for &id in answer_ids {
        if id >= atoms.len() || atoms[id].kind != "answer-heading" { continue; }
        let children: Vec<usize> = candidates.iter()
            .filter(|&&cid| cid < atoms.len() && atoms[cid].dependencies.contains(&id))
            .copied()
            .collect();
        if let Some(&best_child) = children.iter().max_by_key(|&&cid| {
            (intent_relevance(&atoms[cid]), -(atoms[cid].start as i64))
        }) {
            covered.insert(best_child);
        }
    }
    covered
}

/// Return distinct answer IDs for the "hard required" set.
///
/// Mirrors Python `_distinct_answer_ids` used for active-answer selection.
pub(super) fn distinct_answer_ids_for_hard(atoms: &[IntentAtom], answer_ids: &[usize]) -> Vec<usize> {
    distinct_answer_ids(atoms, answer_ids)
}
