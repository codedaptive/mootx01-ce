//! `SourceCatalogEntry` noun struct + `SourceKind`.
//!
//! The durable, queryable record of an external source from which
//! references are learned — the substrate behind the `source` slot of the
//! grounding-driven `learn` verb (spec § 7.8.2: `LearnFrame.source`,
//! `LearnedReference.source`).
//!
//! ## Why it exists
//!
//! Every `LearnedReference` must carry a *genuine* lattice anchor, never a
//! sentinel (P1 mandate). The anchor is a property of the *source*, not of
//! each individual handle: every reference learned from one source inherits
//! that source's lattice position. `SourceCatalogEntry` records the genuine
//! anchor once so `learn` derives each reference's anchor from the catalog
//! entry rather than fabricating one from a bare handle.
//!
//! ## Field shape — spec § 7.8.2 intent
//!
//! The spec names `SourceCatalogEntry` without enumerating columns; these
//! fields realise its intent (a source identifier, its kind, its anchor,
//! and when it was first seen). Dates are `i64` epoch seconds; the SQLite
//! column stays TEXT ISO8601.
//!
//! Derives `PartialEq, Eq` but not `Hash`: the embedded `LatticeAnchor` is not
//! `Hash`, and the other anchored nouns follow the same rule.

mod source_catalog_entry_new;
mod source_catalog_entry_struct;
mod source_kind;
mod source_kind_raw;
#[cfg(test)]
mod tests;

pub use self::source_catalog_entry_struct::SourceCatalogEntry;
pub use self::source_kind::SourceKind;
