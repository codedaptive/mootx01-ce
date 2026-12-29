//! Turn body and the substantive-turn test.

use crate::scanners::scan_turn_filler_re;
use crate::python_text::is_python_whitespace;
use super::speaker_turn::SpeakerTurn;

/// Return the turn body text (stripped).
///
/// Mirrors Python `_turn_body(source, turn)`:
/// `source[turn.body_start:turn.end].strip()`
pub(super) fn turn_body(source_chars: &[char], turn: &SpeakerTurn) -> String {
    let body: String = source_chars[turn.body_start..turn.end].iter().collect();
    body.trim_matches(is_python_whitespace).to_string()
}

/// Return true if the turn has substantial content (not filler).
///
/// Mirrors Python `_substantive_turn(source, turn)`:
/// `body and not TURN_FILLER_RE.fullmatch(body)`
pub(super) fn substantive_turn(source_chars: &[char], turn: &SpeakerTurn) -> bool {
    let body = turn_body(source_chars, turn);
    if body.is_empty() {
        return false;
    }
    // scan_turn_filler_re acts as a fullmatch for the filler patterns.
    // The scanner matches anchored at line start ($); for fullmatch semantics
    // we check that the match spans the entire body.
    let matches = scan_turn_filler_re(&body);
    if let Some(m) = matches.first() {
        // fullmatch: match must span the whole string.
        let body_chars: Vec<char> = body.chars().collect();
        if m.start_cp == 0 && m.end_cp == body_chars.len() {
            return false;
        }
    }
    true
}
