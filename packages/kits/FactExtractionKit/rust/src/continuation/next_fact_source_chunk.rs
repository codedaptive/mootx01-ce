use crate::{FactSourceChunk, FactSourceSpan};

/// Only allocate the next bounded source-exact slice, with explicit scalar/byte cursors.
pub fn next_fact_source_chunk(
    source: &str,
    start: usize,
    start_utf8_byte: usize,
    maximum_characters: usize,
) -> Option<FactSourceChunk> {
    let tail = source.get(start_utf8_byte..)?;
    if tail.is_empty() || maximum_characters == 0 {
        return None;
    }
    let mut end = 0;
    let mut count = 0;
    let mut boundary = None;
    let mut word_boundary = None;
    for (offset, character) in tail.char_indices().take(maximum_characters) {
        end = offset + character.len_utf8();
        count += 1;
        if character.is_whitespace() { word_boundary = Some((end, count)); }
        if count >= maximum_characters / 2 && character == '\n' {
            boundary = Some((end, count));
        }
    }
    if end < tail.len() {
        if let Some(value) = boundary.or(word_boundary) {
            (end, count) = value;
        }
    }
    Some(FactSourceChunk {
        text: tail[..end].to_owned(),
        span: FactSourceSpan {
            start,
            end: start + count,
            start_utf8_byte,
            end_utf8_byte: start_utf8_byte + end,
        },
    })
}
