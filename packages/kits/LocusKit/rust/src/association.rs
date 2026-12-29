//! Association noun struct.
//!
//! A graph-edge noun linking two locations in the MemPalace surface. The
//! edge-shaped noun behind the `association` lexicon entry (association
//! accepts associate, mutate, expunge and recall; it accepts no capture and no
//! withdraw). An association records that two rows belong together — a
//! statistical or dreaming-derived pairing — rather than a typed semantic
//! claim. Vector similarity is the only signal that creates associations:
//! GeniusLocusKit's vector-similarity signal and the dream's associate sweep
//! pair drawers whose vectors are near neighbours and write each pair through
//! the `associate` verb (`Estate::associate`, cookbook §10.8), which any caller
//! may also call directly. This type is the durable record that verb writes.
//! Associations are on the *graph* side of the content-vs-graph distinction
//! (cookbook §9.5.1).
//!
//! This module holds the `Association` value type and its constructor. Its
//! operational accessors are in `association_operational/`; the
//! `associations` table and its persistence are in the DrawerStore backends.
//! Verb behaviour (associate / mutate / expunge / recall) is not implemented
//! in this module.
//!
//! `Association` mirrors `Tunnel` structurally — both are directional
//! edges carrying source + target endpoints (wing + room + optional
//! drawer id), three i64 bitmap columns, and the soft-delete
//! reservation (`tombstoned_at` / `removed_by_batch`) — with two
//! deliberate differences:
//!
//! - **No `kind`.** `Tunnel` carries a typed `TunnelKind` vocabulary; an
//!   association has none. All association-specific semantics live in the
//!   operational bitmap (`association_operational.rs`): the
//!   signal-sources-seen bitset, decay class, and arity.
//! - **A required `lattice_anchor`.** Cookbook §2.7 (I-16) requires every
//!   row to carry a lattice anchor. `Association` anchors to the
//!   lattice-midpoint of its endpoints. `add_association` rejects an empty
//!   `udc_code`.
//!
//! ## Field types
//!
//! - `filed_at` is `i64` epoch milliseconds, not a date type. This is the
//!   convention for every timestamp in the LocusKit Rust port. The SQLite
//!   column is still TEXT ISO8601.
//! - `tombstoned_at` is `Option<i64>` for the same reason.
//! - `Association` derives `PartialEq, Eq` but not `Hash`, because the
//!   embedded `LatticeAnchor` is not `Hash`. `Tunnel` derives `Hash`.


mod association_new;
mod association_struct;
#[cfg(test)]
mod tests;

pub use self::association_struct::Association;
