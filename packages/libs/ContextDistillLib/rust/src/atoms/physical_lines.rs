//! `physical_lines`: the physical lines of a source with their offsets.

/// Split `source` into physical lines with exact code-point spans.
///
/// Mirrors Python `_physical_lines(source, start=0, end=None)`.
///
/// Returns `(start_cp, end_cp, visible)` triples where `visible` has the
/// trailing `\r\n` stripped. `end_cp` includes the newline character, if any.
pub fn physical_lines(source_chars: &[char], start: usize, stop: usize) -> Vec<(usize, usize, String)> {
    let mut lines = Vec::new();
    let mut cursor = start;
    while cursor < stop {
        // Find next '\n' in [cursor, stop).
        let newline = source_chars[cursor..stop]
            .iter()
            .position(|&c| c == '\n')
            .map(|rel| cursor + rel);
        let line_end = match newline {
            Some(idx) => idx + 1, // include the '\n'
            None => stop,
        };
        let raw: String = source_chars[cursor..line_end].iter().collect();
        // rstrip("\r\n") — remove trailing CR and LF.
        let visible: String = raw.trim_end_matches(|c| c == '\r' || c == '\n').to_string();
        lines.push((cursor, line_end, visible));
        cursor = line_end;
    }
    lines
}
