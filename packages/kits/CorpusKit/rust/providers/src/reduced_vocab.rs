//! reduced_vocab.rs — shared IDF-reduced vocabulary selection for the dense
//! distributional-factorization provider (LSA).
//!
//! ## Why this exists
//!
//! LSA builds a DENSE `docs × vocab` matrix and factors it. On a real corpus
//! the vocabulary is tens of thousands of distinct terms, so the fixed-sweep
//! factorization is ~10^15 ops — infeasible, and it hangs the encode drain.
//! This picks a deterministic top-K informative sub-vocabulary so the factored
//! matrix is `docs × K` (feasible). The reduced vocab is a corpus property,
//! consumed by any dense factorization provider; `K` is an optimizer knob.
//!
//! ## Determinism (cross-port bit-identity)
//!
//! The kept set and column order depend ONLY on `(df, term)`: candidates are
//! fully sorted by df DESCENDING then term ascending. Rust `&str` Ord is
//! UTF-8-byte lexicographic, the same order as the Swift port's byte compare,
//! so the selection is byte-identical across ports.

mod default_reduced_vocab_cap;
mod reduced_vocabulary;
mod select_reduced_vocabulary;

pub use default_reduced_vocab_cap::DEFAULT_REDUCED_VOCAB_CAP;
pub use reduced_vocabulary::ReducedVocabulary;
pub use select_reduced_vocabulary::select_reduced_vocabulary;

#[cfg(test)]
mod tests;
