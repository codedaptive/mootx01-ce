//! Room display names for the v2 similar and transcript recall rows.
//!
//! The CognitionKit recipes behind `moot_recall_similar` and
//! `moot_memory_recall_transcript` return `PreciseMatch` rows whose `room` is
//! filled from a node-name map the caller passes in. This boundary passes an
//! empty map, so every row's `room` comes back `""`. [`fill_match_rooms`] sets
//! each row's `room` to the display name of its drawer's parent node after the
//! recipe returns. The pure rule lives in [`fill_match_rooms_with`], which takes
//! the resolver as a parameter so it can be tested without an estate.

mod distinct_parent_ids;
mod fill_match_rooms;
mod fill_match_rooms_with;
#[cfg(test)]
mod room_names_tests;

pub(crate) use distinct_parent_ids::distinct_parent_ids;
pub(crate) use fill_match_rooms::fill_match_rooms;
pub(crate) use fill_match_rooms_with::fill_match_rooms_with;
