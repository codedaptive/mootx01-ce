//! Row lifecycle data types per cookbook §2.3 / §9.1. `RowVerb` is the
//! type-layer closed set of twelve verbs (SUBSTRATETYPES_SPEC §5.4, I-22),
//! not the cookbook §9.2 alphabet or §10 nine verbs. No mapping is defined here.
//!
//! Only the value types live here: `RowState`, `RowVerb`,
//! `RowStateError`, plus the small data-side accessors
//! (`RowState::from_raw`, `RowVerb::token`). The transition
//! table and the `validate` / `check_forbidden_combinations`
//! logic live in substrate-lib's row_state.rs (compute, not data).

mod row_state;
mod row_state_impl;
mod row_state_cluster;
mod row_state_cluster_impl;
mod row_verb;
mod row_verb_impl;
mod row_state_error;
mod display_for_row_state;
mod display_for_row_verb;
mod display_for_row_state_error;
mod error_for_row_state_error;

pub use row_state::RowState;
pub use row_state_cluster::RowStateCluster;
pub use row_state_error::RowStateError;
pub use row_verb::RowVerb;

#[cfg(test)]
mod cluster_tests;
