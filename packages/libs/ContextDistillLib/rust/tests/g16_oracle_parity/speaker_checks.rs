//! Per-case checks for the speaker sections: known speaker, speaker turns, attributed
//! prose and the revision-marker decision.

use super::support::{chars_of, compare, input_str};

use context_distill_lib::atoms::{intent_atoms, known_speaker, speaker_turns};
use context_distill_lib::distiller::render_peer_attributed_prose;
use serde_json::{json, Value};

/// known_speaker: `atoms::known_speaker` returns the speaker and the body's code-point offset,
/// or nothing. The oracle's `None` is JSON null.
pub(super) fn check_known_speaker(case: &Value) -> Result<(), String> {
    let got = match known_speaker(input_str(case)) {
        None => Value::Null,
        Some((speaker, body_start)) => json!({"speaker": speaker, "body_start": body_start}),
    };
    compare(got, &case["expected"])
}

/// speaker_turns: `atoms::speaker_turns` over the input's code points, each turn compared as
/// an object with start, end, first_line_end, body_start and speaker.
pub(super) fn check_speaker_turns(case: &Value) -> Result<(), String> {
    let chars = chars_of(input_str(case));
    let got = Value::Array(
        speaker_turns(&chars)
            .iter()
            .map(|turn| {
                json!({
                    "start": turn.start,
                    "end": turn.end,
                    "first_line_end": turn.first_line_end,
                    "body_start": turn.body_start,
                    "speaker": turn.speaker,
                })
            })
            .collect(),
    );
    compare(got, &case["expected"])
}

/// render_peer_attributed_prose: the rendered prose string. Its line splitting follows
/// Python str.splitlines(), so these cases also exercise the line boundaries.
pub(super) fn check_render(case: &Value) -> Result<(), String> {
    compare(
        json!(render_peer_attributed_prose(input_str(case))),
        &case["expected"],
    )
}

/// revision_marker, bound to the matched decision only.
///
/// The Rust check is an inline `scan_revision_marker_re` call in atoms/intent_atoms_with_peer_dialogue.rs,
/// with no public accessor. The scaffold is one user turn holding the vector text, followed by
/// one answer. The user atom is always in `hard`. The answer atoms join `hard` only through the
/// active-answer branch, which is where the revision check runs. The branch also opens on a
/// question mark or an operative term. These inputs contain no question mark, so a mismatch
/// reflects the revision check or an operative term in the input.
pub(super) fn check_revision_marker(case: &Value) -> Result<(), String> {
    let source = format!(
        "User: {}\nAssistant: The answer is ready for review.",
        input_str(case)
    );
    let result = intent_atoms(&source);
    let answer_ids: Vec<usize> = result
        .atoms
        .iter()
        .filter(|atom| atom.kind.starts_with("answer-"))
        .map(|atom| atom.atom_id)
        .collect();
    if answer_ids.is_empty() {
        return Err(
            "scaffold: no answer atom was produced, so the active-answer decision is not observable"
                .into(),
        );
    }
    let active = answer_ids.iter().any(|id| result.hard.contains(id));
    let want = case["expected"]["matched"]
        .as_bool()
        .expect("expected.matched is a bool");
    if active == want {
        Ok(())
    } else {
        Err(format!("active answer {active}, oracle revision matched {want}"))
    }
}
