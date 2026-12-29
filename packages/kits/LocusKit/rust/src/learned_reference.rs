//! `LearnedReference` noun struct + operational accessors.
//!
//! The durable record of an external reference brought into the estate by
//! the grounding-driven `learn` verb (`learnedReference` is the only noun
//! that accepts `learn`). A *product* noun in the language taxonomy. This
//! module ships the value type and its methods. The `learned_references`
//! table and its persistence are in the DrawerStore backends. The `learn`
//! verb that derives a `LearnedReference` and writes it through the
//! DrawerStore is implemented in `estate_verbs/learn.rs` (`Estate::learn`).
//!
//! ## Field shape — source-grounded
//!
//! Follows the architecture spec § 7.8.2 `LearnedReference` shape
//! (`{rowID, source, handle, mode, three bitmaps}`), with two
//! reconciliations:
//! - `source: SourceCatalogEntry` → `source_catalog_id: String`: the noun
//!   stores the catalog entry's stable identifier, not an embedded value.
//!   The `SourceCatalogEntry` type is implemented in `source_catalog_entry.rs`;
//!   each reference references it by id (like `KGFact.source_drawer_id`) and
//!   inherits the source's lattice anchor.
//! - `mode: LearnMode` lives in the operational bitmap (bit 12) per
//!   cookbook v1.0 § 2.4, not as a struct field — matching every other
//!   LocusKit noun's operational axes.
//!
//! ## Structure
//!
//! Shares the `Association` layout: id, content columns, a required
//! `lattice_anchor` (cookbook § 2.7 / I-16), three i64 bitmaps,
//! `added_by` / `filed_at`, and the soft-delete reservation.
//! Derives `PartialEq, Eq` but **not** `Hash`, because the embedded
//! `LatticeAnchor` is not `Hash`.
//!
//! Field types: `filed_at` is `i64` (unit as documented on the field) and
//! `tombstoned_at` is `Option<i64>`. The SQLite columns are TEXT ISO8601.

mod drift_severity;
mod drift_severity_from_raw;
mod learn_mode;
mod learned_reference_methods;
mod learned_reference_source;
mod learned_reference_source_from_raw;
mod learned_reference_struct;
mod refresh_policy;
mod refresh_policy_raw;
#[cfg(test)]
mod tests;

pub use self::drift_severity::DriftSeverity;
pub use self::learn_mode::LearnMode;
pub use self::learned_reference_source::LearnedReferenceSource;
pub use self::learned_reference_struct::LearnedReference;
pub use self::refresh_policy::RefreshPolicy;
