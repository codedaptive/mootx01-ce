//! Storage for the estate's containment tree.
//!
//! NodeStore wraps PersistenceKit's `Storage` and provides:
//!   - create-on-demand resolution (§7): derive lookup_name from
//!     display_name (§8), match active-only by lookup_name under
//!     parent_id, create if absent, return existing if present.
//!     Tombstoned nodes are invisible to resolution (§5).
//!   - CRUD: get_node, child_nodes (active only), tombstone_node,
//!     root_node.
//!   - Invariant enforcement at write time: I-NT-1 single root,
//!     I-NT-2 depth consistency (parent.depth + 1, max 3),
//!     I-NT-4 name uniqueness within parent (active only),
//!     I-NT-5 referential integrity on parent_id.
//!
//! ## Surface
//!
//! - The persistence-kit trait surface is sync. The backend serialises access
//!   through an internal Mutex.
//! - Methods return `Result<T, LocusKitError>`.
//! - Mutation methods take `now` as an `i64` epoch-millisecond parameter
//!   (deterministic-clock rule).
//! - Ids are `uuid::Uuid`. HLC stamps are `substrate_types::hlc::HLC`.

// Every node id lookup matches each stored spelling (LOCUSKIT_SPEC § ID
// binding). An estate written by the Swift leg stores uppercase ids, and a
// lowercase-only probe would miss every node. Writes use the lowercase form.

mod col;
mod node_from_row;
mod node_store_chests;
mod node_store_create;
mod node_store_merkle_root;
mod node_store_read;
mod node_store_resolve;
mod node_store_struct;
mod t_nodes;
#[cfg(test)]
pub(crate) mod tests;

pub use self::node_store_struct::NodeStore;
pub(crate) use self::node_from_row::node_from_row;
pub(crate) use self::t_nodes::T_NODES;
