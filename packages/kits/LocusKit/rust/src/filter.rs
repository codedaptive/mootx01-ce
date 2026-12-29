//! Recall filter algebra and frames: the `Filter` enum, `RecallFrame`,
//! `Ordering`, `HydrationLevel`, `StateCluster` and `RecallTier`.
//!
//! Per `GENIUSLOCUS_ARCHITECTURE_SPEC_v0.35.md` § 7.9.
//!
//! No `Filter` case takes a raw bit position, mask, or threshold
//! integer. Every case is either a named enum value or a domain-
//! meaningful argument. The evaluator (`bitmap_evaluator.rs`)
//! translates `Filter` cases into the bitmap primitives in
//! `bitmap_ops.rs` internally; callers never write a raw field
//! comparison such as `trust < 4`.
//!
//! ## Scope of this module
//!
//! This module defines the filter types the bitmap evaluator consumes.
//! The `CaptureFrame`, `MutationKind`, and `LearnFrame` verb input
//! frames live in `frames.rs`.

mod filter_enum;
mod hydration_level;
mod lineage_id;
mod ordering;
mod recall_frame;
mod recall_frame_new;
mod recall_tier;
mod state_cluster;
mod wikidata_qid;
#[cfg(test)]
mod tests;

pub use self::filter_enum::Filter;
pub use self::hydration_level::HydrationLevel;
pub use self::lineage_id::LineageID;
pub use self::ordering::Ordering;
pub use self::recall_frame::RecallFrame;
pub use self::recall_tier::RecallTier;
pub use self::state_cluster::StateCluster;
pub use self::wikidata_qid::WikidataQID;
