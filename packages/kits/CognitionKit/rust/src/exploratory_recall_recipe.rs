//! ExploratoryRecall: the `recall_exploratory` recipe (GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4).
//!
//! Runs a random walk with restart from a seed drawer over a wing's
//! drawer-to-drawer tunnel graph, aggregating visit counts in RowId space.
//! Returns the most-visited drawers in descending visit-frequency order,
//! excluding the seed.
//!
//! Drawer ids are UUID strings. The recipe converts each to a `RowId` with
//! `Uuid::as_u128` and recovers the string with `Uuid::from_u128`. The
//! conversion is lossless. Recovered ids use the canonical lowercase form.
//!
//! Layer discipline (SPEC § 7 B-1/B-2, § 9 I-1/I-2):
//!   - Estate read: one `coord.recall_tunnels` call (I-2; no direct substrate).
//!   - Graph build: convert tunnel drawer-id strings to RowIds; build the
//!     `HashMap<RowId, Vec<RowId>>` adjacency (no math).
//!   - Walk: one `RandomWalks::walk_with_restart` call. The engine owns all
//!     walk math; the recipe shapes inputs and relabels outputs (B-1, I-1).
//!
//! Determinism (B-6): the walk's PRNG seed comes from the seed drawer id via
//! `substrate_types::fnv::hash64`, never from a wall clock. The same seed
//! drawer and wing always produce the same ranking.
//!
//! Capability gate: `ExploratoryRecall` is verified before any estate touch
//! (SPEC B-5 (§ 7), § 9 I-3).
//!
//! Cookbook: GENIUSLOCUS_ENGINEERING_COOKBOOK § 7.4 (random walks, exploratory retrieval).

mod exploratory_recall_output;
mod exploratory_result;
mod run_exploratory_recall;

pub use exploratory_recall_output::ExploratoryRecallOutput;
pub use exploratory_result::ExploratoryResult;
pub use run_exploratory_recall::run_exploratory_recall;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
