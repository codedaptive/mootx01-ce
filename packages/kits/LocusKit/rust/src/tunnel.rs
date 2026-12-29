//! Tunnel struct.
//!
//! A typed cross-reference between two locations in the MemPalace
//! surface. Tunnels link wings, rooms, or specific drawers and are
//! stored directionally so that queries can ask "what does this side
//! know about?" without scanning both endpoints. The symmetric-id
//! contract (canonical id is the hash of the sorted endpoint pair) is
//! not enforced at this layer: the caller supplies the id.
//!
//! Source and target endpoints both carry wing + room + optional
//! drawer id. A `None` drawer id at either end means "the room itself"
//! — useful for room-level concepts that are not anchored to any
//! single drawer.
//!
//! `tombstoned_at` and `removed_by_batch` are reserved for the soft-delete
//! workflow. The schema already carries their columns, so that workflow
//! needs no migration.
//!
//! ## Type shapes
//!
//! - `filed_at` is `i64` epoch milliseconds. The SQLite column is TEXT ISO8601.
//! - `tombstoned_at` is `Option<i64>`.
//! - `new` supplies `TunnelKind::References`; callers wanting another kind set
//!   the field directly.

mod tunnel_eq;
mod tunnel_hash;
mod tunnel_methods;
mod tunnel_partial_eq;
mod tunnel_read_direction;
mod tunnel_struct;
#[cfg(test)]
mod tests;

pub use self::tunnel_read_direction::TunnelReadDirection;
pub use self::tunnel_struct::Tunnel;
