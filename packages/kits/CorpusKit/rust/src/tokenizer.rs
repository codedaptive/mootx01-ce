// tokenizer.rs: the module index plus the `Tokenizer` trait (a child file named tokenizer.rs would repeat the module's name).
//! Tokenizer trait. Concrete implementations (BERT WordPiece for the MiniLM span
//! encoder, and the `DeterministicTokenizer` test stub) live in the sibling
//! `corpus-kit-providers` crate. Core `corpus-kit` ships the trait, the default
//! `keyword_tokens` helper, and the crate-private keyword scan behind it.

mod default_keyword_tokens;
mod scan_keyword_tokens;

pub use default_keyword_tokens::default_keyword_tokens;
pub(crate) use scan_keyword_tokens::scan_keyword_tokens;

pub trait Tokenizer: Send + Sync {
    /// Stable identifier for the tokenizer's vocabulary. Bumped
    /// when the vocab changes.
    fn vocab_id(&self) -> &str;

    /// Maximum sequence length the upstream model accepts.
    fn max_tokens(&self) -> usize;

    /// ID assigned to the [PAD] / padding token.
    fn pad_token_id(&self) -> i32;

    /// ID assigned to the [UNK] / unknown token.
    fn unknown_token_id(&self) -> i32;

    /// Tokenize text into model-ready IDs. Implementations are
    /// responsible for truncation to `max_tokens`.
    fn tokenize(&self, text: &str) -> Vec<i32>;

    /// Split text into BM25-style keyword tokens. Default
    /// implementation lowercases and keeps runs of Unicode-alphabetic
    /// or ASCII-digit characters, splitting on everything else.
    fn keyword_tokens(&self, text: &str) -> Vec<String> {
        default_keyword_tokens(text)
    }
}

#[cfg(test)]
mod tests;
