//! `pipe_spans`: the pipe-separated spans of a line.

use crate::scanners::scan_pipe_split_re;
use crate::python_text::is_python_whitespace;

/// Split `text` on `\s+\|\s+` into trimmed sub-spans.
///
/// Mirrors Python `_pipe_spans(text, start)`.
///
/// Returns `(abs_start, abs_end, visible)` triples where coordinates are
/// code-point offsets into the full source (shifted by `start`).
pub fn pipe_spans(text: &str, start_cp: usize) -> Vec<(usize, usize, String)> {
    // Use scan_pipe_split_re which returns separator match positions.
    let separators = scan_pipe_split_re(text);
    if separators.is_empty() {
        let chars: Vec<char> = text.chars().collect();
        let left = chars.iter().position(|c| !is_python_whitespace(*c)).unwrap_or(chars.len());
        let right = chars.iter().rposition(|c| !is_python_whitespace(*c)).map_or(0, |p| p + 1);
        if right > left {
            return vec![(
                start_cp + left,
                start_cp + right,
                chars[left..right].iter().collect(),
            )];
        }
        return vec![(start_cp, start_cp + chars.len(), text.to_string())];
    }

    // Build bounds and ends from separators (mirrors Python zip logic).
    // bounds[0]=0, bounds[i+1]=sep[i].end_cp; ends[i]=sep[i].start_cp, ends[-1]=len(text_chars)
    let text_chars: Vec<char> = text.chars().collect();
    let text_cp_len = text_chars.len();

    let mut bounds: Vec<usize> = vec![0];
    let mut ends: Vec<usize> = Vec::new();
    for sep in &separators {
        ends.push(sep.start_cp);
        bounds.push(sep.end_cp);
    }
    ends.push(text_cp_len);

    let mut result = Vec::new();
    for (left_cp, right_cp) in bounds.iter().zip(ends.iter()) {
        let raw: Vec<char> = text_chars[*left_cp..*right_cp].to_vec();
        let trim_left = raw.iter().position(|c| !is_python_whitespace(*c)).unwrap_or(raw.len());
        let trim_right = raw.iter().rposition(|c| !is_python_whitespace(*c)).map_or(0, |p| p + 1);
        if trim_right > trim_left {
            result.push((
                start_cp + left_cp + trim_left,
                start_cp + left_cp + trim_right,
                raw[trim_left..trim_right].iter().collect(),
            ));
        }
    }
    result
}
