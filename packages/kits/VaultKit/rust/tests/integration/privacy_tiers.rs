//! Privacy tiers enforcement on the bulk channels, through a real temp vault directory:
//! every test exports to or imports from vault files on disk.
//!
//! Fixture corpus (expectations shared with the other port): four drawers, one
//! per sensitivity
//! value, in one room. Expected counts under the default scope: 2 exported
//! (normal + elevated = Normal tier), 1 excluded private (restricted),
//! 1 excluded secret. Under `BelievedIncludingPrivate`: 3 exported,
//! 0 excluded private, 1 excluded secret.
//!
//! The KG-fact tier tests over the export projection, which touch no files, are the unit
//! program's `privacy_tiers.rs`.

mod support;
mod pending_head_support;
mod export_tiers;
mod kg_fact_exclusion;
mod sensitivity_frontmatter;
mod sensitivity_floor;
mod receipts;
mod refused_update;
