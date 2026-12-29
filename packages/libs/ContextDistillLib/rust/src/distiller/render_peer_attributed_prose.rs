//! `render_peer_attributed_prose`: selected peer turns as attributed prose.

use crate::python_text::{is_python_whitespace, py_splitlines, py_strip};

/// Renders selected named-peer turns as one attributed prose stream.
///
/// Splits on Python str.splitlines() boundaries (LF, VT, FF, CR, CR+LF,
/// FS/GS/RS, NEL, LS/PS), strips each line with Python str.strip() semantics
/// via py_strip, and formats lines matching the speaker-colon pattern as
/// `Speaker said: \u{201C}body\u{201D}` clauses joined by a single space.
/// Mirrors Python render_peer_attributed_prose exactly.
pub fn render_peer_attributed_prose(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let lines = py_splitlines(&chars);

    lines.iter().filter_map(|raw_line| {
        // Python str.strip() semantics via py_strip.
        let stripped = py_strip(raw_line);
        if stripped.is_empty() { return None; }

        // Pattern: ^([A-Za-z][A-Za-z ._-]{0,31}):\s*(.*)$
        let mut cursor = 0;
        if !stripped[cursor].is_ascii_alphabetic() {
            return Some(stripped.iter().collect::<String>());
        }
        cursor += 1;
        let mut tail_count = 0usize;
        while cursor < stripped.len() && tail_count < 31 {
            let v = stripped[cursor] as u32;
            let allowed = (v >= 0x41 && v <= 0x5A)
                || (v >= 0x61 && v <= 0x7A)
                || v == 0x20  // space
                || v == 0x2E  // '.'
                || v == 0x5F  // '_'
                || v == 0x2D; // '-'
            if !allowed { break; }
            cursor += 1;
            tail_count += 1;
        }
        if cursor >= stripped.len() || stripped[cursor] != ':' {
            return Some(stripped.iter().collect::<String>());
        }
        let speaker: String = stripped[..cursor].iter().collect();
        cursor += 1; // skip ':'
        // Skip \s* after colon using Python whitespace semantics.
        while cursor < stripped.len() && is_python_whitespace(stripped[cursor]) {
            cursor += 1;
        }
        let body: String = stripped[cursor..].iter().collect();
        Some(format!("{speaker} said: “{body}”"))
    }).collect::<Vec<_>>().join(" ")
}
