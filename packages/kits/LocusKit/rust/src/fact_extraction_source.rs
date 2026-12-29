//! Which drawers owe fact extraction.
//!
//! A drawer is a fact-extraction source while it is not tombstoned and its
//! state (bits 0-5 of `adjective_bitmap`, the `g_state_cluster` column) is
//! currently believed (declared Cluster A, raws 0-3) or is exactly
//! `superseded` (raw 16). Supersession preserves the evidence a source carries,
//! so a superseded drawer stays extractable and its facts stay publishable;
//! decayed, withdrawn and expired drawers (raw 17-19) and the terminal cluster
//! do not become eligible merely because history is useful. An undeclared raw
//! reads as `.rejected` and is not a source.

use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};

use crate::adjectives::State;
use crate::declared_state_raws;
use crate::drawer::Drawer;

mod drawer_fact_extraction_source;
mod fact_extraction_source_predicate;

pub(crate) use fact_extraction_source_predicate::fact_extraction_source_predicate;

#[cfg(test)]
mod tests;
