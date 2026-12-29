//! Container node in the estate's containment tree.
//!
//! The estate is a fixed-depth tree: estate (depth 0), wing (depth 1), room (depth 2),
//! and chest (depth 3, ADR-026) under a room. Drawers are leaf nodes in the `drawers`
//! table, not the `nodes` table. Container nodes carry lifecycle state
//! (active/tombstoned) with HLC timestamps for temporal filtering,
//! supporting the as-of read surface (NT-P1).
//!
//! Two name fields (§8): `display_name` preserves first-writer casing;
//! `lookup_name` is normalized (NFC + lowercase + whitespace-collapse)
//! and used for resolution and uniqueness enforcement.
//!
//! ## Type shapes
//!
//! Wall-clock times are `i64` epoch milliseconds, not a date type; the Swift `Node`
//! carries `Date` for the same instant. Ids are `uuid::Uuid`;
//! HLC is `substrate_types::hlc::HLC`.

mod node_methods;
mod node_struct;
#[cfg(test)]
mod tests;

pub use self::node_struct::Node;
