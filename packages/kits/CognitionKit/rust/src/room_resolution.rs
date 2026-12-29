//! Room display-name resolution shared by the recall recipes.
//!
//! A recall row's `room` is the display name of the drawer's parent node, `""`
//! when the node is unknown. The recipes that resolve names themselves collect
//! the distinct parent node ids of their rows and make one GLK
//! `try_resolve_drawer_node_names` call; a resolver error is returned as a
//! `SubstrateError`. This module holds that collection rule: an empty parent
//! id never reaches the resolver, and the resolver is not called when no id
//! remains. It also holds the projections of recall hits and
//! selected-signal reads to `PreciseMatch` rows, and the span-hit rule every
//! recipe row follows (twins of Swift's `RoomNameResolution`).

mod distinct_parent_ids;
mod hit_span;
mod pool_then_dated_span_hits;
mod precise_matches;
mod resolve_room_names;
mod resolve_room_names_with;
mod room;
mod signal_matches;
mod span_hits_by_id;

pub(crate) use distinct_parent_ids::distinct_parent_ids;
pub(crate) use hit_span::hit_span;
pub(crate) use pool_then_dated_span_hits::pool_then_dated_span_hits;
pub(crate) use precise_matches::precise_matches;
pub(crate) use resolve_room_names::resolve_room_names;
pub(crate) use resolve_room_names_with::resolve_room_names_with;
pub(crate) use signal_matches::signal_matches;
pub(crate) use span_hits_by_id::span_hits_by_id;

#[cfg(test)]
mod tests;
