//! Proposal noun struct.
//!
//! A proposed change to the substrate, awaiting confirmation. The
//! row-shaped noun behind the `proposal` lexicon entry (proposal
//! accepts mutate, withdraw, expunge, recall). A proposal records an
//! intended write — "create this tunnel", "mutate this drawer",
//! "promote this association" — that a confirmation step (human, agent,
//! or automated threshold) later accepts or rejects. The propose path
//! is the substrate's only autonomous write surface per cookbook §10.7.
//!
//! This module holds the `Proposal` value type and its methods. Its
//! operational accessors are in `proposal_operational/`; the `proposals`
//! table and its persistence are in the DrawerStore backends. The `propose` verb
//! is implemented in `estate_verbs/propose.rs::Estate::propose`; other verb
//! paths (accept / reject / withdraw / expunge / recall on proposals)
//! route through the standard DrawerStore mutation surface.
//!
//! `Proposal` mirrors `KGFact` structurally (an identity, three i64
//! bitmap columns, and content fields) and adds a required
//! `lattice_anchor`. Per cookbook §2.7 (I-16) every row carries a lattice
//! anchor; proposals are anchored to their target's anchor.
//!
//! Three i64 bitmap columns carry the operational axes:
//!
//! - `adjective_bitmap` — the proposal's own lifecycle state, trust,
//!   sensitivity, exportability per cookbook §2.3. The `state` accessor
//!   decodes the lifecycle axis (`Pending` → `Accepted` / `Rejected` /
//!   `Withdrawn`).
//! - `operational_bitmap` — proposal kind, target object type,
//!   confirmation source, generated-by class, confidence bucket per
//!   cookbook §2.4 ("Proposal operational"). See
//!   `proposal_operational.rs`.
//! - `provenance_bitmap` — source type, confirmation, confidence,
//!   channel, sensitivity per `provenance.rs`.
//!
//! All three bitmaps default to `0` so callers constructing a bare
//! proposal get the safe baseline without threading every axis through
//! the call site.
//!
//! ## Type shapes
//!
//! - `filed_at` is `i64` epoch milliseconds. The SQLite column is TEXT ISO8601.
//! - Callers supply `id`; there is no default.
//! - `Proposal` derives `PartialEq` and `Eq` but not `Hash`, because the
//!   embedded `LatticeAnchor` is not `Hash`.

mod proposal_methods;
mod proposal_struct;
#[cfg(test)]
mod tests;

pub use self::proposal_struct::Proposal;
