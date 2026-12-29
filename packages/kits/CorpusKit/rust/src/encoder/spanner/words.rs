// words.rs: `words`, the product's word split.

use crate::tokenizer::default_keyword_tokens;

/// The product's word split: lowercase runs of Unicode-alphabetic and
/// ASCII-digit characters, everything else a separator. This is
/// `default_keyword_tokens`, the same split BM25 indexes with, so a span's
/// word bounds address the same words the lexical lane matched.
pub fn words(content: &str) -> Vec<String> {
    default_keyword_tokens(content)
}
