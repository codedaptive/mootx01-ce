//! `normalized_atom_text`: the normalised text duplicate detection compares.

use crate::scanners::scan_list_marker_re;
use crate::python_text::{is_python_whitespace, py_casefold};
use super::intent_atom::IntentAtom;
use super::known_speaker::known_speaker;

/// Normalise atom text for duplicate detection.
///
/// Mirrors Python `_normalized_atom_text(atom)`.
pub(crate) fn normalized_atom_text(atom: &IntentAtom) -> String {
    let mut text = atom.text.clone();
    // For list items, strip the marker.
    if atom.kind == "list-item" || atom.kind == "answer-list-item" {
        if atom.kind == "answer-list-item" {
            // Strip speaker prefix if present.
            if let Some((_spk, body_cp)) = known_speaker(&text) {
                let chars: Vec<char> = text.chars().collect();
                text = chars[body_cp..].iter().collect();
            }
        }
        // Strip the list marker (`LIST_MARKER_RE.sub("", text, count=1)`).
        let list_marks = scan_list_marker_re(&text);
        if let Some(m) = list_marks.first() {
            let chars: Vec<char> = text.chars().collect();
            text = chars[m.end_cp..].iter().collect();
        }
    }
    // Collapse Python whitespace and strip before full casefold, as the oracle does.
    let collapsed = text.split(is_python_whitespace)
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    py_casefold(&collapsed.chars().collect::<Vec<_>>()).iter().collect()
}
