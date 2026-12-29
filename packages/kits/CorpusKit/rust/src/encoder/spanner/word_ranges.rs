// word_ranges.rs: `word_ranges`, the byte range of each word of `words`.

use std::ops::Range;

use crate::tokenizer::scan_keyword_tokens;

/// The range of each word of `words(content)` in `content`, in UTF-8 byte
/// offsets: index `i` pairs with `words(content)[i]`, and `&content[r]`
/// slices the word as written. Ranges are ascending and each covers its word's
/// original text, so a word whose lowercase changes length (`İ`) or folds
/// (`Σ`, `ς`) still spans the bytes it was written with. The ranges come from the same
/// scan as `words`, so the two never drift.
pub fn word_ranges(content: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    scan_keyword_tokens(content, |range, _| ranges.push(range));
    ranges
}
