//! Digest, token-estimation, and enrichment-split utilities.
//!
//! `source_digest`, `estimate_tokens` and `split_enrichment` are pure
//! functions with no I/O, randomness or clock reads.

mod source_digest;
mod estimate_tokens;
mod split_enrichment;
mod find_trailer_pub;
mod find_trailer;

#[cfg(test)]
mod tests;

pub use source_digest::source_digest;
pub use estimate_tokens::estimate_tokens;
pub use split_enrichment::split_enrichment;
pub use find_trailer_pub::find_trailer_pub;
