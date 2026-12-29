//! `sentence_spans`: the sentence spans of a line.

use crate::python_text::is_python_whitespace;
use super::period_is_abbreviation::period_is_abbreviation;

/// Split `paragraph` into sentence spans.
///
/// Mirrors Python `_sentence_spans(text, base=0)`.
///
/// All offsets in the returned tuples are code-point offsets into the
/// FULL source string (shifted by `base`).
pub fn sentence_spans(paragraph: &str, base: usize) -> Vec<(usize, usize, String)> {
    let chars: Vec<char> = paragraph.chars().collect();
    let n = chars.len();
    let mut spans: Vec<(usize, usize, String)> = Vec::new();
    let mut start = 0usize;

    for index in 0..n {
        let char = chars[index];

        // Newline is a boundary only when the preceding visible char already ends a sentence.
        let newline_boundary = if char == '\n' {
            // `previous = text[:index].rstrip()`
            let before: String = chars[..index].iter().collect();
            let previous = before.trim_end_matches(is_python_whitespace);
            !previous.is_empty() && {
                let last = previous.chars().last().unwrap();
                ".!?。！？".contains(last)
            }
        } else {
            false
        };

        // Chinese/Japanese punctuation, Western punctuation with space following.
        let boundary = newline_boundary
            || "。！？".contains(char)
            || ((".!?".contains(char))
                && (index + 1 == n
                    || is_python_whitespace(chars[index + 1]))
                && !(char == '.' && period_is_abbreviation(&chars, index)));

        if !boundary {
            continue;
        }

        // raw = text[start..index+1]
        let raw: Vec<char> = chars[start..index + 1].to_vec();
        let left = raw.iter().position(|c| !is_python_whitespace(*c)).unwrap_or(raw.len());
        let right = raw.iter().rposition(|c| !is_python_whitespace(*c)).map_or(0, |p| p + 1);
        if right > left {
            spans.push((
                base + start + left,
                base + start + right,
                raw[left..right].iter().collect(),
            ));
        }
        start = index + 1;
    }

    // Tail: if start < len(text)
    if start < n {
        let raw: Vec<char> = chars[start..].to_vec();
        let left = raw.iter().position(|c| !is_python_whitespace(*c)).unwrap_or(raw.len());
        let right = raw.iter().rposition(|c| !is_python_whitespace(*c)).map_or(0, |p| p + 1);
        if right > left {
            spans.push((
                base + start + left,
                base + start + right,
                raw[left..right].iter().collect(),
            ));
        }
    }

    spans
}
