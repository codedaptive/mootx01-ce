//! Intent-relevance score of an atom, its term set and the action stems it reads.

use std::collections::HashSet;
use crate::scanners::{scan_date_re, scan_number_re};
use crate::terms::normalized_terms;
use super::intent_atom::IntentAtom;

/// Action words used by `_intent_relevance`.
///
/// Mirrors Python `ACTION_WORDS` frozenset.
const ACTION_WORDS: &[&str] = &[
    "agreed", "approved", "assigned", "build", "built", "cancel", "changed",
    "choose", "decided", "deliver", "due", "failed", "fixed", "launch",
    "must", "need", "planned", "prefer", "preferred", "prefers",
    "preference", "favorite", "routine", "regularly", "usually", "required",
    "ship", "shipped", "should", "started", "stop", "will", "won't",
];

/// Action stems derived from ACTION_WORDS via `_normalized_terms`.
/// Computed lazily via `action_stems()`.
fn action_stems() -> HashSet<String> {
    let mut stems = HashSet::new();
    for word in ACTION_WORDS {
        for term in normalized_terms(word) {
            stems.insert(term);
        }
    }
    stems
}

/// Return the set of normalised terms for `atom.text`.
///
/// Mirrors Python `_atom_terms(atom) = set(_normalized_terms(atom.text))`.
fn atom_terms(atom: &IntentAtom) -> HashSet<String> {
    normalized_terms(&atom.text).into_iter().collect()
}

/// Score an atom for intent relevance.
///
/// Mirrors Python `_intent_relevance(atom)`.
pub(super) fn intent_relevance(atom: &IntentAtom) -> i64 {
    let terms = atom_terms(atom);
    let stems = action_stems();
    let mut score: i64 = (terms.len() as i64) * 10;
    score += (scan_date_re(&atom.text).len() as i64) * 160;
    score += (scan_number_re(&atom.text).len() as i64) * 100;
    score += terms.iter().filter(|t| stems.contains(*t)).count() as i64 * 140;
    score += match atom.kind.as_str() {
        "fenced-code" | "indented-code" => 300,
        "table" => 280,
        "diagram" => 240,
        "list-item" => 220,
        "heading" => 180,
        "answer-fenced-code" | "answer-indented-code" => 300,
        "answer-table" => 280,
        "answer-diagram" => 240,
        "answer-list-item" => 220,
        "answer-heading" => 180,
        _ => 0,
    };
    score
}
