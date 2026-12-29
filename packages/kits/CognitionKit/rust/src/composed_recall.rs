//! The composed-recall executor (`moot_recall_composed`,
//! DECISION_REVISION_TRACE_RECALL_2026-10-10 § 4): one recipe whose configuration names
//! the operators that fill each slot and how each works. No presets: every
//! slot is the caller's.
//!
//! ```text
//! GATHER    each source returns a set of memory ids: `Search` runs an
//!           existing recall door as a GLK recall; `Chain` walks tunnels of
//!           the named kinds out of anchor memories (`chain_walk`). The sets
//!           combine by union, intersection, or feed (each source scoped to
//!           the previous set through `Filter::IdIn`). Gather never ranks.
//! BOUND     `bound_rows`: the gathered ids the caller's filter admits
//!           (lifecycle and the `as_of` bound), with time and placement.
//! SEQUENCE  `order` oldest first (by event time or chain position), `split`
//!           into units, `order_units` by first or last time.
//! SELECT    one `score_units_*` read per requested signal (one column each,
//!           never fused), `threshold` (membership only, order unchanged),
//!           `apply_revisions` when asked, `pick`.
//! RETURN    `hydrate_units`: the picked units' bodies, whole and in member
//!           order, within the per-unit budget. The only body read.
//! ```
//!
//! Layer discipline (COGNITIONKIT_SPEC § 7, B-1/B-2): this recipe sequences
//! GeniusLocusKit verbs and the GLK pure operators and does set algebra on id
//! lists (union, intersection, scoping); every scoring, thresholding,
//! ordering and picking computation is GLK's. Read-only (B-6). A
//! configuration that names no gather source, a source with nothing to walk
//! or search, a threshold on a column `select.score` does not request, or a
//! non-positive count is refused with `RecipeError::InvalidConfiguration`
//! before any read, never defaulted.
//!
//! The configuration crosses the wire as JSON (`ComposedRecallConfig`): the
//! GLK parameter enums' serde shape, a `TunnelKind` as its raw integer, and a
//! `TunnelReadDirection` as its raw string. The filter and the `as_of` instant
//! are built by the caller (the ARIA door) and travel beside it in
//! `ComposedRecallRequest`.

mod composed_recall_config;
mod composed_recall_name;
mod composed_recall_request;
mod composed_recall_result;
mod composed_recall_trace;
mod composed_select;
mod composed_sequence;
mod gather_combine;
mod gather_ids;
mod gather_source;
mod id_set_algebra;
mod read_direction_raw;
mod refuse;
mod run_composed_recall;
mod substrate;
mod tunnel_kinds_raw;
mod validate;

pub use composed_recall_config::ComposedRecallConfig;
pub use composed_recall_name::COMPOSED_RECALL_NAME;
pub use composed_recall_request::ComposedRecallRequest;
pub use composed_recall_result::ComposedRecallResult;
pub use composed_recall_trace::ComposedRecallTrace;
pub use composed_select::ComposedSelect;
pub use composed_sequence::ComposedSequence;
pub use gather_combine::GatherCombine;
pub use gather_source::GatherSource;
pub use run_composed_recall::run_composed_recall;
pub use validate::validate;
