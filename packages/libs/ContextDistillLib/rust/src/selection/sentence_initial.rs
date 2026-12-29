//! `sentence_initial`: whether a position starts a sentence.

use crate::python_text::is_python_whitespace;

/// Return true when code-point position `start` is sentence-initial in
/// `source_chars` (Python `_sentence_initial`).
///
/// Walks backward from `start - 1`: a newline marks a sentence start;
/// whitespace and the punctuation `-*>•([{"'` are skipped; the first other
/// character must be one of `.!?` to count as sentence-final.
pub fn sentence_initial(source_chars: &[char], start: usize) -> bool {
    // Guard: nothing before the first character is always sentence-initial.
    if start == 0 {
        return true;
    }
    let mut cursor = start as isize - 1;
    while cursor >= 0 {
        let ch = source_chars[cursor as usize];
        if ch == '\n' {
            return true;
        }
        // Python: source[cursor].isspace() or source[cursor] in "-*>•([{\"'"
        if is_python_whitespace(ch) || "-*>•([{\"'".contains(ch) {
            cursor -= 1;
            continue;
        }
        break;
    }
    // cursor < 0 → we reached BOF without finding a non-space non-punc char.
    if cursor < 0 {
        return true;
    }
    // Otherwise the character at cursor is the non-space, non-punc char
    // immediately before `start`.  Sentence-final if it is ".!?\n".
    let ch = source_chars[cursor as usize];
    ch == '.' || ch == '!' || ch == '?' || ch == '\n'
}
