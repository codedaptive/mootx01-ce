//! The atom and turn renderers the structured whitespace parity tests share.

use context_distill_lib::atoms::{speaker_turns, structured_atoms, IntentAtom, SpeakerTurn};

/// Renders each atom as `start-end:kind`, matching the Swift helper.
pub(super) fn span_labels(atoms: &[IntentAtom]) -> Vec<String> {
    atoms
        .iter()
        .map(|a| format!("{}-{}:{}", a.start, a.end, a.kind))
        .collect()
}

/// Runs `structured_atoms` over the whole of `source`.
pub(super) fn structured(source: &str) -> (Vec<IntentAtom>, Vec<String>) {
    let chars: Vec<char> = source.chars().collect();
    structured_atoms(&chars, 0, chars.len())
}

/// Renders each speaker turn as `start-end/first_line_end/body_start:speaker`, matching
/// the Swift `turnLabels` helper, so one expectation pins every field of the turn.
pub(super) fn turn_labels(turns: &[SpeakerTurn]) -> Vec<String> {
    turns
        .iter()
        .map(|t| format!("{}-{}/{}/{}:{}", t.start, t.end, t.first_line_end, t.body_start, t.speaker))
        .collect()
}

/// Runs `speaker_turns` over the whole of `source`.
pub(super) fn turns_of(source: &str) -> Vec<SpeakerTurn> {
    let chars: Vec<char> = source.chars().collect();
    speaker_turns(&chars)
}

/// The exact text of each atom, matching the Swift `atoms.map(\.text)` checks.
pub(super) fn atom_texts(atoms: &[IntentAtom]) -> Vec<String> {
    atoms.iter().map(|a| a.text.clone()).collect()
}
