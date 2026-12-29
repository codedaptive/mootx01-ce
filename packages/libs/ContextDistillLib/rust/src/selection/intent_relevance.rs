//! Intent-relevance score of an atom, and the action stems it reads. These selection
//! scoring helpers mirror the atoms module's.

use std::collections::HashSet;
use crate::atoms::IntentAtom;
use crate::terms::normalized_terms;
use crate::scanners::{scan_date_re, scan_number_re};
use super::atom_terms::atom_terms;

/// Action words used by `intent_relevance`.  Mirrors Python `ACTION_WORDS`.
const ACTION_WORDS: &[&str] = &[
    "agreed", "approved", "assigned", "build", "built", "cancel", "changed",
    "choose", "decided", "deliver", "due", "failed", "fixed", "launch",
    "must", "need", "planned", "prefer", "preferred", "prefers",
    "preference", "favorite", "routine", "regularly", "usually", "required",
    "ship", "shipped", "should", "started", "stop", "will", "won't",
];

/// Share the immutable normalised action stems across all atom scores.
/// Mirrors Python `ACTION_STEMS = frozenset(_normalized_terms(w) for w in ACTION_WORDS)`.
fn action_stems() -> &'static HashSet<String> {
    static STEMS: std::sync::OnceLock<HashSet<String>> = std::sync::OnceLock::new();
    STEMS.get_or_init(|| {
        let mut stems = HashSet::new();
        for &word in ACTION_WORDS {
            for term in normalized_terms(word) {
                stems.insert(term);
            }
        }
        stems
    })
}

/// Score an atom for intent relevance.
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
