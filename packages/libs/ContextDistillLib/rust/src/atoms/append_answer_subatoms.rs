//! Sub-atoms of an answer turn.

use super::intent_atom::IntentAtom;
use super::speaker_turn::SpeakerTurn;
use super::append_exact_atom::append_exact_atom;
use super::is_list_line::is_list_line;
use super::known_speaker::known_speaker;
use super::structured_atoms::structured_atoms;

/// Append structured sub-atoms for one substantive answer turn.
///
/// Mirrors Python `_append_answer_subatoms(atoms, source, turn, dependencies)`.
///
/// Returns `(new_atom_ids, unsupported)`.
pub(super) fn append_answer_subatoms(
    atoms: &mut Vec<IntentAtom>,
    source_chars: &[char],
    turn: &SpeakerTurn,
    dependencies: Vec<usize>,
) -> (Vec<usize>, Vec<String>) {
    let (parts, unsupported) = structured_atoms(source_chars, turn.start, turn.end);
    let mut ids: Vec<usize> = Vec::new();
    let base_id = atoms.len();

    for (part_index, part) in parts.iter().enumerate() {
        // Re-base part dependencies from their local (0-based) IDs to the
        // absolute IDs in the growing `atoms` list.
        let part_deps: Vec<usize> = part.dependencies.iter()
            .map(|d| base_id + d)
            .collect();

        // Merge with the turn-level dependencies, deduplicating.
        let mut all_deps: Vec<usize> = dependencies.clone();
        for d in &part_deps {
            if !all_deps.contains(d) {
                all_deps.push(*d);
            }
        }

        // Prefix-based kind adjustment (only for first part).
        let mut part_kind = format!("answer-{}", part.kind);
        if part_index == 0 {
            // Python: if speaker_prefix and is_list_line(text after prefix): kind = "list-item"
            if let Some((_spk, body_cp)) = known_speaker(&part.text) {
                let part_chars: Vec<char> = part.text.chars().collect();
                let after_speaker: String = part_chars[body_cp..].iter().collect();
                if is_list_line(&after_speaker) {
                    part_kind = "answer-list-item".to_string();
                }
            }
        }

        let atom = append_exact_atom(
            atoms, source_chars,
            part.start, part.end,
            &part_kind,
            Some(turn.speaker.as_str()),
            all_deps,
            false,
        );
        ids.push(atom.atom_id);
    }

    // Fallback: if no sub-atoms were produced, emit the whole turn.
    if ids.is_empty() {
        let atom = append_exact_atom(
            atoms, source_chars,
            turn.start, turn.end,
            "answer-turn",
            Some(turn.speaker.as_str()),
            dependencies,
            false,
        );
        ids.push(atom.atom_id);
    }

    (ids, unsupported)
}
