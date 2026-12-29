//! Pipeline-p2 categorizer stage. Design and measured rationale:
//! DECISION_DENSE_LANE_ENRICHMENT.
//! Deterministic end to end (HMM word-class baseline, bundled FDC canon).
//!
//! Runs only the word-class `ssc_facts` path. Named-entity tagging has no Rust
//! crate, so `ssc_facts` values differ across ports by design
//! (GENIUSLOCUSKIT_SPEC, "ssc_facts generation per port").
//!
//! Schema 19: `facts(content)` returns the bare pair list stored in the
//! `ssc_facts` column; `enrichment_trailer` renders the same pairs in the
//! grammar-v1 `(*[ … ]*)` trailer format.

mod enrichment_max_facts;
mod enrichment_trailer;
mod facts;
mod grammar_safe;
mod max_phrase_words;
mod min_noun_length;
mod query_anchor;
mod stopwords;

pub use enrichment_max_facts::ENRICHMENT_MAX_FACTS;
pub use enrichment_trailer::enrichment_trailer;
pub use facts::facts;
pub(crate) use max_phrase_words::MAX_PHRASE_WORDS;
pub(crate) use min_noun_length::MIN_NOUN_LENGTH;
pub use query_anchor::query_anchor;
pub(crate) use stopwords::STOPWORDS;

#[cfg(test)]
mod enrichment_stage_tests;
