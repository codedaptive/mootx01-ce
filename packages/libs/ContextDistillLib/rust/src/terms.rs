//! Term normalisation: `_normalized_terms` from `distill_plus_converter.py`.
//!
//! - [`SCORING_STOPWORDS`]: basic filler-word set plus extended grammatical stopwords.
//! - [`normalized_terms`]: lowercases, extracts `WORD_RE` tokens, drops stopwords
//!   and tokens shorter than 2 characters, then applies the fixed stemmer.
//!
//! `WORD_RE` (`[A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*`) is matched by
//! `crate::scanners::scan_word_re`; no regex engine is used.

mod is_stopword;
mod scoring_stopwords;
mod is_scoring_stopword;
mod stem_suffixes;
mod normalized_terms;
mod is_query_stopword;
mod query_terms;

#[cfg(test)]
mod tests;

pub use is_stopword::is_stopword;
pub use scoring_stopwords::SCORING_STOPWORDS;
pub use is_scoring_stopword::is_scoring_stopword;
pub use normalized_terms::normalized_terms;
pub use is_query_stopword::is_query_stopword;
pub use query_terms::query_terms;
