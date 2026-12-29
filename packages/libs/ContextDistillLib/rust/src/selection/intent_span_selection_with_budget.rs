//! `intent_span_selection_with_budget`: intent-span selection under a byte budget.
//! Over 150 lines: one function, kept whole: splitting it would change its logic.
//! Duplicate detection uses the shared `atoms::normalized_atom_text` helper.

use std::collections::{HashMap, HashSet};
use crate::python_text::is_python_whitespace;
use serde_json::{json, Map, Value};
use crate::atoms::{
    dependency_closure, intent_atoms_with_peer_dialogue, normalized_atom_text, IntentAtom,
};
use super::intent_span_result::IntentSpanResult;
use super::selection_budget_fallback::{SELECTION_MAX_ATOMS, selection_budget_fallback};
use super::atom_terms::atom_terms;
use super::intent_relevance::intent_relevance;
use super::overlap_permille::overlap_permille;
use super::portable_span_offsets::portable_span_offsets;
use super::render_exact::render_exact;
use super::selection_bytes::selection_bytes;

/// Intent-span version tag embedded in every `selection_details` dict.
/// Mirrors Python `INTENT_SPAN_VERSION = "intent-span-v22-authority-closure"`.
const INTENT_SPAN_VERSION: &str = "intent-span-v22-authority-closure";

pub fn intent_span_selection_with_budget(
    source: &str,
    applied_trailer_bytes: usize,
    peer_dialogue: bool,
    bounded: bool,
) -> IntentSpanResult {
    let source_chars: Vec<char> = source.chars().collect();
    let source_bytes = source.len(); // UTF-8 byte count

    // Step 1: Build atoms.
    let result = intent_atoms_with_peer_dialogue(source, peer_dialogue);
    let atoms = result.atoms;
    if bounded && atoms.len() > SELECTION_MAX_ATOMS {
        return selection_budget_fallback(source, atoms.len());
    }
    let hard = result.hard;
    let coverage = result.coverage;
    let mut unsupported = result.unsupported;
    let mode_details = result.mode_details;

    // Step 2: Build atom lookup map and initial selection (closure of hard | coverage).
    let atom_by_id: HashMap<usize, &IntentAtom> = atoms.iter()
        .map(|a| (a.atom_id, a))
        .collect();

    let initial_selected: HashSet<usize> = hard.union(&coverage).copied().collect();
    let mut selected = if atoms.is_empty() {
        HashSet::new()
    } else {
        dependency_closure(&atom_by_id, initial_selected)
    };

    // Step 3: Budget computation: 35% for unprotected document-exchange, otherwise 55%.
    let mode_str = mode_details.get("mode")
        .and_then(Value::as_str)
        .unwrap_or("document");
    let protected = mode_details.get("protected_document_structure")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let budget_percent: usize = if mode_str == "document-exchange" && !protected {
        35
    } else {
        55
    };

    // Python: budget = max(512, source_bytes * budget_percent // 100 - applied_trailer_bytes)
    // Python integer floor division (//); Rust `/` matches for non-negative values.
    // Saturating subtraction prevents underflow when trailer is larger than the percent slice.
    let raw_budget = (source_bytes * budget_percent / 100).saturating_sub(applied_trailer_bytes);
    let budget: usize = std::cmp::max(512, raw_budget);

    // Step 4: preserve_all_short: include all atoms when the source is small (<= 512 bytes, or a document <= 2048).
    let preserve_all_short = source_bytes <= 512
        || (mode_str == "document" && source_bytes <= 2048);

    if preserve_all_short && !atoms.is_empty() {
        selected = dependency_closure(&atom_by_id, atom_by_id.keys().copied().collect());
    }

    // Step 5: Pre-compute per-atom scoring data (terms, relevance, normalized text).
    let terms_by_id: HashMap<usize, HashSet<String>> = atoms.iter()
        .map(|a| (a.atom_id, atom_terms(a)))
        .collect();
    let relevance_by_id: HashMap<usize, i64> = atoms.iter()
        .map(|a| (a.atom_id, intent_relevance(a)))
        .collect();
    let normalized_by_id: HashMap<usize, String> = atoms.iter()
        .map(|a| (a.atom_id, normalized_atom_text(a)))
        .collect();

    // Step 6: Greedy ranked-utility selection loop (Python `while remaining:`).
    // Ties break on (utility, relevance, -start); atom IDs are unique, so the choice is deterministic.
    let mut remaining: Vec<&IntentAtom> = atoms.iter()
        .filter(|a| !selected.contains(&a.atom_id)
            && a.kind != "heading"
            && a.kind != "answer-heading"
            && a.kind != "peer-speaker-prefix")
        .collect();
    let mut budget_rejected: Vec<Value> = Vec::new();

    // The union of the selected atoms' terms and normalised texts, kept
    // current as atoms are admitted; rebuilding it from `selected` on every
    // iteration would be quadratic in the atom count. Only ids admitted since
    // the previous iteration are added.
    let mut selected_terms: HashSet<String> = selected.iter()
        .flat_map(|id| terms_by_id.get(id).into_iter().flatten().cloned())
        .collect();
    let mut selected_normalized: HashSet<String> = selected.iter()
        .filter_map(|id| normalized_by_id.get(id).cloned())
        .collect();

    // Dependency closure retains every selected id, so the selected set only grows.
    // Each candidate's maximum overlap is monotone: initialize it once and fold in
    // newly admitted ids instead of an O(R^2 * S) recompute over all selected ids.
    // This vector stays parallel to `remaining`, including ids pulled in by closure.
    let mut max_overlaps: Vec<i64> = remaining.iter().map(|atom| {
        let terms = &terms_by_id[&atom.atom_id];
        selected.iter()
            .filter_map(|id| terms_by_id.get(id))
            .map(|selected_terms| overlap_permille(terms, selected_terms))
            .max()
            .unwrap_or(0)
    }).collect();

    while !remaining.is_empty() {

        // Score every remaining atom.
        // Python: utility = relevance * 1000 + novelty * 120 - max_overlap * 300
        let mut best_score: Option<(i64, i64, i64)> = None; // (utility, relevance, neg_start)
        let mut best_index = 0usize;

        for (i, atom) in remaining.iter().enumerate() {
            let terms = &terms_by_id[&atom.atom_id];
            let novelty = (terms.difference(&selected_terms).count()) as i64;
            let max_overlap = max_overlaps[i];
            let relevance = relevance_by_id[&atom.atom_id];
            let utility = relevance * 1000 + novelty * 120 - max_overlap * 300;
            let score = (utility, relevance, -(atom.start as i64));
            if best_score.map_or(true, |b| score > b) {
                best_score = Some(score);
                best_index = i;
            }
        }

        let atom = remaining.remove(best_index);
        max_overlaps.remove(best_index);

        // Exact-duplicate check: skip if normalised text already selected.
        if selected_normalized.contains(&normalized_by_id[&atom.atom_id]) {
            budget_rejected.push(json!({
                "atom_id": atom.atom_id,
                "kind": atom.kind,
                "bytes": atom.text.len(),
                "reason": "exact-duplicate",
            }));
            continue;
        }

        // Budget check: include only if dependency-closed set fits.
        let proposed = dependency_closure(&atom_by_id,
            selected.iter().copied().chain(std::iter::once(atom.atom_id)).collect());
        if selection_bytes(&source_chars, &atoms, &proposed) <= budget {
            for id in proposed.difference(&selected) {
                if let Some(terms) = terms_by_id.get(id) {
                    selected_terms.extend(terms.iter().cloned());
                    // Closure may select an id still in remaining; include its self-overlap too.
                    for (candidate, max_overlap) in remaining.iter().zip(max_overlaps.iter_mut()) {
                        *max_overlap = (*max_overlap).max(overlap_permille(
                            &terms_by_id[&candidate.atom_id], terms));
                    }
                }
                if let Some(norm) = normalized_by_id.get(id) { selected_normalized.insert(norm.clone()); }
            }
            selected = proposed;
        } else {
            budget_rejected.push(json!({
                "atom_id": atom.atom_id,
                "kind": atom.kind,
                "bytes": atom.text.len(),
                "reason": "complete-atom-does-not-fit",
            }));
        }
    }

    // Step 7: Render the selected atoms.
    let (core, spans) = render_exact(&source_chars, &atoms, &selected, &hard);
    let selected_bytes = core.len(); // UTF-8 bytes

    // Step 8: Check for empty core.
    if !atoms.is_empty() && core.trim_matches(is_python_whitespace).is_empty() {
        unsupported.sort();
        unsupported.dedup();
        unsupported.push("no-complete-atom-fits-budget".to_string());
        unsupported.sort();
        unsupported.dedup();
    }

    // Step 9: Attach UTF-8 byte offsets to spans.
    let portable_spans = portable_span_offsets(&source_chars, &spans);

    // Step 10: Build selection_details (without trailer_projection).
    // hard_closure is `_dependency_closure(atom_by_id, hard | coverage)` if atoms, else empty.
    let hard_closure_initial: HashSet<usize> = hard.union(&coverage).copied().collect();
    let hard_closure: HashSet<usize> = if atoms.is_empty() {
        HashSet::new()
    } else {
        dependency_closure(&atom_by_id, hard_closure_initial)
    };

    let mut hard_sorted: Vec<usize> = hard.iter().copied().collect();
    hard_sorted.sort_unstable();
    let mut coverage_sorted: Vec<usize> = coverage.iter().copied().collect();
    coverage_sorted.sort_unstable();
    let mut hard_closure_sorted: Vec<usize> = hard_closure.iter().copied().collect();
    hard_closure_sorted.sort_unstable();

    // Start with mode_details fields (spread semantics of Python **mode_details).
    let mut details: Map<String, Value> = Map::new();
    // "selection" and "intent_span_version" come first in Python dict, but
    // JSON serialisation is order-insensitive; comparison is field-by-field.
    details.insert("selection".into(), json!("intent-span-exact-source-atoms"));
    details.insert("intent_span_version".into(), json!(INTENT_SPAN_VERSION));
    // Spread mode_details (mirrors Python **mode_details).
    for (k, v) in &mode_details {
        details.insert(k.clone(), v.clone());
    }
    details.insert("core_budget_bytes".into(), json!(budget));
    details.insert("core_budget_percent".into(), json!(budget_percent));
    details.insert("selected_core_bytes".into(), json!(selected_bytes));
    details.insert("budget_overflow".into(), json!(selected_bytes > budget));
    details.insert("empty_core".into(), json!(core.trim_matches(is_python_whitespace).is_empty()));
    details.insert("preserve_all_short_document".into(), json!(preserve_all_short));
    details.insert("hard_required_atom_ids".into(),
        Value::Array(hard_sorted.into_iter().map(|v| json!(v)).collect()));
    details.insert("query_coverage_atom_ids".into(),
        Value::Array(coverage_sorted.into_iter().map(|v| json!(v)).collect()));
    details.insert("dependency_closed_atom_ids".into(),
        Value::Array(hard_closure_sorted.into_iter().map(|v| json!(v)).collect()));
    details.insert("budget_rejected_atoms".into(), Value::Array(budget_rejected));
    details.insert("unsupported_shapes".into(),
        Value::Array(unsupported.into_iter().map(Value::String).collect()));
    details.insert("exact_source_spans".into(), json!(true));

    IntentSpanResult {
        compact_core: core,
        selected_source_spans: portable_spans,
        selection_details: details,
    }
}
