//! `intent_atoms_with_peer_dialogue`: the intent atoms of a source, with the optional peer lane.
//! Over 150 lines: one function, kept whole: splitting it would change its logic.

use std::collections::{HashMap, HashSet};
use serde_json::{json, Map, Value};
use crate::scanners::{
    scan_dialogue_filler_only_re, scan_greeting_only_re, scan_operative_re,
    scan_polarity_only_re, scan_revision_marker_re, scan_transform_followup_re,
    scan_turn_filler_re,
};
use crate::python_text::is_python_whitespace;
use crate::terms::{normalized_terms, query_terms};
use super::intent_atom::IntentAtom;
use super::intent_atoms_result::IntentAtomsResult;
use super::known_speaker_sets::{KNOWN_ANSWER_SPEAKERS, KNOWN_USER_SPEAKERS};
use super::answer_ids::{answer_coverage_ids, distinct_answer_ids_for_hard};
use super::append_answer_subatoms::append_answer_subatoms;
use super::append_exact_atom::append_exact_atom;
use super::embedded_user_fact_atoms::embedded_user_fact_atoms;
use super::find_document_exchange::find_document_exchange;
use super::peer_speaker_turns::peer_speaker_turns;
use super::reindex_atoms::reindex_atoms;
use super::speaker_turns::speaker_turns;
use super::structured_atoms::structured_atoms;
use super::substantive_turn::{substantive_turn, turn_body};

/// Produce intent-span atoms for `source`, optionally enabling the additive
/// v23 peer-dialogue lane after document exchange and before genuine dialogue.
///
/// Handles these topology modes:
/// - embedded-transcript
/// - document-exchange
/// - peer-dialogue (v23 only)
/// - genuine-dialogue
/// - document
///
/// Mirrors Python `_intent_atoms(source, peer_dialogue=...)`.
pub fn intent_atoms_with_peer_dialogue(
    source: &str,
    peer_dialogue: bool,
) -> IntentAtomsResult {
    let source_chars: Vec<char> = source.chars().collect();
    let total_cp = source_chars.len();

    // --- Mode 1: embedded-transcript ---
    let embedded = embedded_user_fact_atoms(&source_chars);
    if !embedded.is_empty() {
        let hard: HashSet<usize> = embedded.iter()
            .filter(|a| a.hard_required)
            .map(|a| a.atom_id)
            .collect();
        let user_fact_count = hard.len();
        let assistant_count = embedded.iter().filter(|a| a.kind == "embedded-assistant-turn").count();
        let context_line_count = embedded.iter().filter(|a| a.kind == "embedded-context-line").count();
        let prefix_count = embedded.iter().filter(|a| a.kind == "embedded-line-prefix").count();
        let mut mode_details = Map::new();
        mode_details.insert("mode".into(), json!("embedded-transcript"));
        mode_details.insert("embedded_user_fact_count".into(), json!(user_fact_count));
        mode_details.insert("embedded_assistant_turn_count".into(), json!(assistant_count));
        mode_details.insert("embedded_context_line_count".into(), json!(context_line_count));
        mode_details.insert("embedded_line_prefix_count".into(), json!(prefix_count));
        return IntentAtomsResult {
            atoms: embedded,
            hard,
            coverage: HashSet::new(),
            unsupported: vec![],
            mode: "embedded-transcript".to_string(),
            mode_details,
        };
    }

    let turns = speaker_turns(&source_chars);

    // --- Mode 2: document-exchange ---
    if let Some((request_turn, doc_start, answer_turn)) =
        find_document_exchange(&source_chars, &turns)
    {
        let mut atoms: Vec<IntentAtom> = Vec::new();
        let request_atom = append_exact_atom(
            &mut atoms, &source_chars,
            request_turn.start, request_turn.first_line_end,
            "operative-request",
            Some(request_turn.speaker.as_str()),
            vec![],
            true,
        );
        let (doc_atoms, unsupported) = structured_atoms(&source_chars, doc_start, answer_turn.start);
        let reindexed = reindex_atoms(&doc_atoms, atoms.len(), None, None);
        atoms.extend(reindexed);

        // Query coverage — find atoms that contain query terms.
        let request_body: String = source_chars[request_turn.body_start..request_turn.first_line_end]
            .iter().collect();
        let query = query_terms(&request_body);
        let mut coverage: HashSet<usize> = HashSet::new();
        let doc_ids: HashSet<usize> = atoms.iter()
            .filter(|a| doc_start <= a.start && a.start < answer_turn.start)
            .map(|a| a.atom_id)
            .collect();
        // For each term, find the best matching atom (shortest text, earliest start).
        for term in &query {
            let matches_for_term: Vec<&IntentAtom> = atoms.iter()
                .filter(|a| doc_ids.contains(&a.atom_id) && a.kind != "heading")
                .filter(|a| normalized_terms(&a.text).contains(term))
                .collect();
            if let Some(best) = matches_for_term.iter().min_by_key(|a| (a.text.len(), a.start)) {
                coverage.insert(best.atom_id);
            }
        }

        // protected_document_structure: true if any document atom has a
        // structured kind. Mirrors Python `_intent_atoms` document-exchange path.
        let protected_document = atoms.iter()
            .filter(|a| doc_start <= a.start && a.start < answer_turn.start)
            .any(|a| matches!(
                a.kind.as_str(),
                "fenced-code" | "indented-code" | "table" | "diagram"
                | "list-item" | "unsupported-unclosed-fence"
                | "unsupported-oversized-unstructured"
            ));

        // Sort query terms for stable output (mirrors Python `sorted(query)`).
        let mut query_sorted: Vec<String> = query.into_iter().collect();
        query_sorted.sort();

        let mut mode_details = Map::new();
        mode_details.insert("mode".into(), json!("document-exchange"));
        mode_details.insert("query_terms".into(), Value::Array(
            query_sorted.into_iter().map(Value::String).collect()
        ));
        mode_details.insert("protected_document_structure".into(), json!(protected_document));
        mode_details.insert("derived_answer_omitted".into(), json!({
            "start": answer_turn.start,
            "end": answer_turn.end,
            "speaker": answer_turn.speaker,
            "reason": "generated-transform-not-source-evidence",
        }));

        return IntentAtomsResult {
            atoms,
            hard: HashSet::from([request_atom.atom_id]),
            coverage,
            unsupported,
            mode: "document-exchange".to_string(),
            mode_details,
        };
    }

    // --- Mode 3: named peer-dialogue (v23 only) ---
    if peer_dialogue {
        let peer_turns = peer_speaker_turns(&source_chars);
        if !peer_turns.is_empty() {
            let mut atoms: Vec<IntentAtom> = Vec::new();
            let mut unsupported: Vec<String> = Vec::new();
            let mut discarded_turns: Vec<Value> = Vec::new();

            for turn in &peer_turns {
                let body = turn_body(&source_chars, turn);
                let body_len = body.chars().count();
                let is_fullmatch = |matches: Vec<crate::scanners::ScannerMatch>| {
                    matches.first().is_some_and(|m| {
                        m.start_cp == 0 && m.end_cp == body_len
                    })
                };
                if body.is_empty()
                    || is_fullmatch(scan_turn_filler_re(&body))
                    || is_fullmatch(scan_greeting_only_re(&body))
                    || is_fullmatch(scan_dialogue_filler_only_re(&body))
                {
                    discarded_turns.push(json!({
                        "speaker": turn.speaker,
                        "start": turn.start,
                        "reason": "filler",
                    }));
                    continue;
                }

                let prefix = append_exact_atom(
                    &mut atoms, &source_chars, turn.start, turn.body_start,
                    "peer-speaker-prefix", Some(turn.speaker.as_str()),
                    vec![], false,
                );
                let (parts, problems) = structured_atoms(
                    &source_chars, turn.body_start, turn.end);
                unsupported.extend(problems);
                if parts.is_empty() {
                    append_exact_atom(
                        &mut atoms, &source_chars, turn.body_start, turn.end,
                        "peer-dialogue-turn", Some(turn.speaker.as_str()),
                        vec![prefix.atom_id], false,
                    );
                    continue;
                }

                let base_id = atoms.len();
                for part in parts {
                    let mut dependencies = vec![prefix.atom_id];
                    dependencies.extend(part.dependencies.iter()
                        .map(|dependency| base_id + dependency));
                    // Order-preserving set dedup mirrors Python dict.fromkeys.
                    let mut seen_deps = HashSet::new();
                    dependencies.retain(|dep| seen_deps.insert(*dep));
                    append_exact_atom(
                        &mut atoms, &source_chars, part.start, part.end,
                        &format!("peer-{}", part.kind),
                        Some(turn.speaker.as_str()), dependencies, false,
                    );
                }
            }

            if atoms.iter().any(|atom| atom.kind != "peer-speaker-prefix") {
                unsupported.sort();
                unsupported.dedup();
                let mut peer_speakers: Vec<String> = peer_turns.iter()
                    .map(|turn| turn.speaker.clone()).collect();
                peer_speakers.sort();
                peer_speakers.dedup();
                let mut mode_details = Map::new();
                mode_details.insert("mode".into(), json!("peer-dialogue"));
                mode_details.insert("peer_speakers".into(), json!(peer_speakers));
                mode_details.insert("peer_turn_count".into(), json!(peer_turns.len()));
                mode_details.insert("discarded_turns".into(), Value::Array(discarded_turns));
                return IntentAtomsResult {
                    atoms,
                    hard: HashSet::new(),
                    coverage: HashSet::new(),
                    unsupported,
                    mode: "peer-dialogue".to_string(),
                    mode_details,
                };
            }
        }
    }

    // --- Mode 4: genuine-dialogue ---
    if turns.len() >= 2 {
        let mut atoms: Vec<IntentAtom> = Vec::new();
        let mut hard: HashSet<usize> = HashSet::new();
        let mut coverage: HashSet<usize> = HashSet::new();
        let mut unsupported: Vec<String> = Vec::new();
        let mut consumed_answers: HashSet<usize> = HashSet::new();
        let mut turn_atom_ids: HashMap<usize, Vec<usize>> = HashMap::new();
        // Track non-substantive user turns for mode_details.discarded_turns.
        // Mirrors Python `discarded` list in `_intent_atoms` genuine-dialogue path.
        let mut discarded_turns: Vec<Value> = Vec::new();

        let substantive_user_indexes: Vec<usize> = turns.iter().enumerate()
            .filter(|(_, t)| KNOWN_USER_SPEAKERS.contains(&t.speaker.as_str())
                && substantive_turn(&source_chars, t))
            .map(|(i, _)| i)
            .collect();
        let last_substantive_user = substantive_user_indexes.last().copied();

        // Dialogue-prefix context (text before the first speaker turn).
        if turns[0].start > 0 {
            let prefix_text: String = source_chars[..turns[0].start].iter().collect();
            if !prefix_text.trim_matches(is_python_whitespace).is_empty() {
                let prefix_atom = append_exact_atom(
                    &mut atoms, &source_chars,
                    0, turns[0].start,
                    "dialogue-prefix-context",
                    None, vec![], true,
                );
                hard.insert(prefix_atom.atom_id);
            }
        }

        for index in 0..turns.len() {
            let turn = &turns[index];
            if !KNOWN_USER_SPEAKERS.contains(&turn.speaker.as_str()) {
                continue;
            }
            if !substantive_turn(&source_chars, turn) {
                // Record filler turns for mode_details, mirroring Python:
                // discarded.append({"speaker": turn.speaker, "start": turn.start,
                //                   "reason": "filler"})
                discarded_turns.push(json!({
                    "speaker": turn.speaker,
                    "start": turn.start,
                    "reason": "filler",
                }));
                continue;
            }

            // Check if this user turn depends on the preceding answer turn.
            let mut dependencies: Vec<usize> = Vec::new();
            let user_body = turn_body(&source_chars, turn);
            if index > 0 {
                let context_turn = &turns[index - 1];
                let context_body = turn_body(&source_chars, context_turn);
                let polarity = !scan_polarity_only_re(&user_body).is_empty()
                    && {
                        // fullmatch semantics.
                        let user_chars: Vec<char> = user_body.chars().collect();
                        scan_polarity_only_re(&user_body).first()
                            .map_or(false, |m| m.start_cp == 0 && m.end_cp == user_chars.len())
                    };
                let context_needed = polarity
                    || (user_body.len() <= 160 && context_body.contains('?'))
                    || (user_body.len() <= 280 && !scan_transform_followup_re(&user_body).is_empty());
                if context_needed
                    && KNOWN_ANSWER_SPEAKERS.contains(&context_turn.speaker.as_str())
                    && substantive_turn(&source_chars, context_turn)
                {
                    let context_ids = if let Some(ids) = turn_atom_ids.get(&(index - 1)) {
                        ids.clone()
                    } else {
                        let (ids, probs) = append_answer_subatoms(
                            &mut atoms, &source_chars, context_turn, vec![]);
                        unsupported.extend(probs);
                        turn_atom_ids.insert(index - 1, ids.clone());
                        ids
                    };
                    hard.extend(context_ids.iter().copied());
                    dependencies = context_ids;
                }
            }

            // Emit the user turn atom.
            let user_atom = append_exact_atom(
                &mut atoms, &source_chars,
                turn.start, turn.end,
                "substantive-user-turn",
                Some(turn.speaker.as_str()),
                dependencies,
                true,
            );
            turn_atom_ids.insert(index, vec![user_atom.atom_id]);
            hard.insert(user_atom.atom_id);

            // Find and process answer turns that follow.
            let mut answer_indexes: Vec<usize> = Vec::new();
            for answer_index in (index + 1)..turns.len() {
                let answer_turn = &turns[answer_index];
                if KNOWN_USER_SPEAKERS.contains(&answer_turn.speaker.as_str()) {
                    break;
                }
                if !consumed_answers.contains(&answer_index)
                    && KNOWN_ANSWER_SPEAKERS.contains(&answer_turn.speaker.as_str())
                    && substantive_turn(&source_chars, answer_turn)
                {
                    answer_indexes.push(answer_index);
                }
            }

            for &paired_answer_index in &answer_indexes {
                let answer_turn = &turns[paired_answer_index];
                let answer_ids = if let Some(ids) = turn_atom_ids.get(&paired_answer_index) {
                    ids.clone()
                } else {
                    let (ids, probs) = append_answer_subatoms(
                        &mut atoms, &source_chars,
                        answer_turn,
                        vec![user_atom.atom_id],
                    );
                    unsupported.extend(probs);
                    turn_atom_ids.insert(paired_answer_index, ids.clone());
                    ids
                };

                // Query coverage.
                let cov_ids = answer_coverage_ids(&atoms, &answer_ids);
                coverage.extend(cov_ids);

                // Hard set: active answer.
                let active_answer = Some(index) == last_substantive_user
                    && (user_body.contains('?')
                        || !scan_operative_re(&user_body).is_empty()
                        || !scan_revision_marker_re(&user_body).is_empty());
                if active_answer {
                    let distinct = distinct_answer_ids_for_hard(&atoms, &answer_ids);
                    hard.extend(distinct);
                }
                consumed_answers.insert(paired_answer_index);
            }
        }

        // Process any answer turns not yet consumed.
        for index in 0..turns.len() {
            if turn_atom_ids.contains_key(&index) { continue; }
            let turn = &turns[index];
            if KNOWN_ANSWER_SPEAKERS.contains(&turn.speaker.as_str())
                && substantive_turn(&source_chars, turn)
            {
                let (ids, probs) = append_answer_subatoms(
                    &mut atoms, &source_chars, turn, vec![]);
                unsupported.extend(probs);
                turn_atom_ids.insert(index, ids);
            }
        }

        if !atoms.is_empty() {
            let mut unsup_sorted: Vec<String> = unsupported.into_iter().collect();
            unsup_sorted.sort();
            unsup_sorted.dedup();
            let mut mode_details = Map::new();
            mode_details.insert("mode".into(), json!("genuine-dialogue"));
            mode_details.insert("discarded_turns".into(), Value::Array(discarded_turns));
            return IntentAtomsResult {
                atoms,
                hard,
                coverage,
                unsupported: unsup_sorted,
                mode: "genuine-dialogue".to_string(),
                mode_details,
            };
        }
    }

    // --- Mode 5: document ---
    let (atoms, unsupported) = structured_atoms(&source_chars, 0, total_cp);
    // Mirrors Python mode_details for document: {"mode": "document"}
    let mut mode_details_doc = Map::new();
    mode_details_doc.insert("mode".into(), json!("document"));
    IntentAtomsResult {
        atoms,
        hard: HashSet::new(),
        mode_details: mode_details_doc,
        coverage: HashSet::new(),
        unsupported,
        mode: "document".to_string(),
    }
}
