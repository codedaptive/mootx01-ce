// token_compaction/recapitalize_sentences.rs
//
// `recapitalize_sentences`.

/// Sentence-start recapitalization: a sentence start is the string
/// start or the first non-whitespace char after ".", "!", "?" followed by
/// whitespace/end (ellipsis members and in-number dots excluded); only an
/// ASCII lowercase letter at the boundary is uppercased.
pub fn recapitalize_sentences(text: &str) -> String {
    let mut scalars: Vec<char> = text.chars().collect();
    let mut at_sentence_start = true;
    for i in 0..scalars.len() {
        let s = scalars[i];
        let is_ws = s == ' ' || s == '\t' || s == '\n' || s == '\r';
        if at_sentence_start && !is_ws {
            if s.is_ascii_lowercase() {
                scalars[i] = s.to_ascii_uppercase();
            }
            at_sentence_start = false;
        }
        if s == '.' || s == '!' || s == '?' {
            let followed_by_break = i + 1 == scalars.len()
                || matches!(scalars[i + 1], ' ' | '\t' | '\n' | '\r');
            let ellipsis_member = s == '.' && i > 0 && scalars[i - 1] == '.';
            if followed_by_break && !ellipsis_member {
                at_sentence_start = true;
            }
        }
    }
    scalars.into_iter().collect()
}
