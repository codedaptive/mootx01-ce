//! The document-exchange turn pair of a transcript.

use crate::scanners::scan_operative_re;
use crate::python_text::is_python_whitespace;
use super::known_speaker_sets::{KNOWN_ANSWER_SPEAKERS, KNOWN_USER_SPEAKERS};
use super::speaker_turn::SpeakerTurn;
use super::substantive_turn::substantive_turn;

/// Return true if `text` is a short operative directive (Python `_short_operative`).
///
/// A `?` makes a question-style request operative without an OPERATIVE_RE
/// keyword prefix. The limit is 280 UTF-8 bytes, as in the oracle.
fn short_operative(text: &str) -> bool {
    let body = text.trim_matches(is_python_whitespace);
    if body.is_empty() {
        return false;
    }
    // len(body.encode("utf-8")) <= 280 — Python UTF-8 byte length.
    if body.len() > 280 {
        return false;
    }
    // "?" in body OR OPERATIVE_RE.match(body)
    body.contains('?') || !scan_operative_re(body).is_empty()
}

/// Find a document-exchange pattern: operative request + pasted document +
/// authoritative answer.
///
/// Mirrors Python `_find_document_exchange(source, turns)`.
pub(super) fn find_document_exchange<'a>(
    source_chars: &[char],
    turns: &'a [SpeakerTurn],
) -> Option<(&'a SpeakerTurn, usize, &'a SpeakerTurn)> {
    for (index, turn) in turns.iter().enumerate() {
        if !KNOWN_USER_SPEAKERS.contains(&turn.speaker.as_str()) {
            continue;
        }
        let first_body: String = source_chars[turn.body_start..turn.first_line_end]
            .iter().collect();
        let first_body_trimmed = first_body.trim_matches(is_python_whitespace);
        let continuation_start = turn.first_line_end;
        if !short_operative(first_body_trimmed) {
            continue;
        }
        let answers: Vec<&SpeakerTurn> = turns[index + 1..]
            .iter()
            .filter(|t| KNOWN_ANSWER_SPEAKERS.contains(&t.speaker.as_str())
                && substantive_turn(source_chars, t))
            .collect();
        if answers.is_empty() {
            continue;
        }
        let answer = *answers.last().unwrap();
        let continuation: String = source_chars[continuation_start..answer.start]
            .iter().collect();
        if continuation.len() < 800 {
            continue;
        }
        let immediate_payload: String = source_chars[continuation_start..turn.end]
            .iter().collect();
        if immediate_payload.len() < 800 {
            continue;
        }
        return Some((turn, continuation_start, answer));
    }
    None
}
