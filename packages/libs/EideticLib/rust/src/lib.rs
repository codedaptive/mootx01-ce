//! EideticLib, the deterministic text-to-anchor utility. Pass a
//! term to `lookup`; get back an `Anchor` carrying an FDC code, the
//! dominant concept's Wikidata Q-ID, a confidence, and the FDC
//! signatures version that produced the answer.
//!
//! The FDC encoder lives in the `lattice_lib` crate (frame / lexicon /
//! signatures / concept-bag / stemmer / matcher). `lookup` delegates to
//! `lattice_lib::Fdc::encode_anchor` and uses the pinned artifacts embedded
//! in that crate. Content that must not add novel tokens to the learning
//! pool goes through `lookup_no_record_with_kind`, which delegates to
//! `Fdc::encode_anchor_for_content_no_record`.

pub mod anchor;
pub mod scored_anchor;
pub mod segmenter;
pub mod lattice_code_state;

mod anchor_from_encoded;
mod classify;
mod lookup;
mod lookup_no_record_with_kind;
mod version;
mod warm;

pub use anchor::Anchor;
pub use lattice_code_state::{LatticeCodeGrammar, LatticeCodeState, classify_lattice_code};
pub use classify::classify;
pub use lookup::lookup;
pub use lookup_no_record_with_kind::lookup_no_record_with_kind;
pub use version::VERSION;
pub use warm::warm;
