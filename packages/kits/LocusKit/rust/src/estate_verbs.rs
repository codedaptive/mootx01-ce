//! Estate verb surface.
//!
//! Implements the seven ARIA verbs (`capture`, `recall`, `withdraw`,
//! `expunge`, `mutate`, `reanchor`, `learn`) plus additional estate
//! operations (`capture_batch`, `capture_tunnel`, `seed_wing`,
//! `propose`, `associate`, KG-fact and diary accessors, etc.).
//! `learn` derives a `LearnedReference` from a `SourceCatalogEntry`
//! (spec § 7.8.2).
//!
//! Per `GENIUSLOCUS_ARCHITECTURE_SPEC_v0.35.md` § 7.8.1.
//!
//! ## Deterministic clock rule
//!
//! The verbs and the source writes take their clock as a `now: i64`
//! parameter (epoch milliseconds) and never read the system clock, so each
//! is deterministic and testable without mocking one: `capture`, `recall`,
//! `withdraw`, `mutate_at`, `reanchor_at`, `reanchor_anchor_at`,
//! `reanchor_anchor_if`, and the derived-column writes (`set_ssc_facts_at`,
//! `set_span_indexed_at`, `set_facts_extracted`,
//! `mark_fact_extraction_rejected_at`, `mark_fact_extraction_settled_at`,
//! `insert_recall_traces_at`, and the `DrawerStore` methods they pass
//! through to). None of them has a clockless form. This is the
//! deterministic-engine rule (LOCUSKIT_SPEC I-6).
//! Capture event timestamps report the supplied clock in epoch seconds,
//! converted from epoch milliseconds at the telemetry boundary.
//!
//! ## Concurrency and error shape
//!
//! - `Estate` is a `Clone + Send + Sync` struct. The concrete `DrawerStore`
//!   impl (`DrawerStoreCore`'s internal `Mutex`) serialises access.
//! - Fallible verbs return `Result<T, LocusKitError>`.
//! - `recall` is non-throwing and returns a `RecallStream` directly, not
//!   wrapped in `Result`. An internal-read failure is named on
//!   `RecallStream::degraded_stages`: callers read `degraded_stages()` to
//!   tell a FAILED read from a GENUINE-EMPTY result. See `recall` and
//!   spec § 7.8.1 / LOCUSKIT SPEC § 5 B-3.
//! - The container fingerprint OR aggregate prunes recall (spec § 11.5).
//!   When the filter chain carries a prunable filter, `recall` calls
//!   `DrawerStore::room_level_fingerprints` to enumerate container entries,
//!   prunes with `BitmapEvaluator::container_survives` at wing and room
//!   level, then fetches rows only from surviving containers via
//!   `DrawerStore::drawers_in_wing_room`. Id- and wing-scoped chains load
//!   their scope first, uncapped (B-11b / B-11a). Other non-prunable chains
//!   take the bounded corpus scan (`all_drawers_bounded_desc` /
//!   `all_drawers_bounded_projected_desc`). The pruning path applies
//!   `prefix(scan_bound)`; the walk-back path returns every live row of its
//!   final window, which can exceed `scan_bound` rows.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical Swift and
// Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. The write gate, `audit_gate::admit`,
// lives in substrate-lib (`substrate_lib::audit_gate`).
// See packages/libs/Substrate{Types,Kernel,ML,Lib}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

mod chest_rebin_verb;
mod chest_range;
mod room_member;
mod frame_filtered_drawers;
mod recall_candidate_cap;

pub use chest_rebin_verb::CHEST_REBIN_VERB;
pub use chest_range::ChestRange;
pub use room_member::RoomMember;
pub use frame_filtered_drawers::FrameFilteredDrawers;
pub use recall_candidate_cap::RECALL_CANDIDATE_CAP;

/// Stable stage identifiers for recall internal-read failures. Centralised so
/// the strings cannot drift from `RecallStream::degraded_stages`' documented
/// vocabulary.
pub(crate) mod recall_stage;

/// Defined verb sets for the two write paths that accept a caller-supplied
/// free-form verb string. Every other audit-write path either threads a typed
/// `RowVerb` through `substrate_lib::audit_gate::admit` (row-mutation
/// verbs: capture/mutate/withdraw/... — never a bare string, already
/// constrained by the type system) or hardcodes its own verb literal
/// internally (`append_encode_complete_marker` → `"encodeComplete"`,
/// `append_reindex_complete_marker` → `"reindexComplete"` — not
/// caller-reachable). These two take `verb: &str` as a public parameter, so
/// the sets below are what stops a caller writing an arbitrary string into
/// the estate's evidence surface.
///
/// Centralised here (not duplicated ad hoc at each call site) so the two
/// write boundaries that key off them — `Estate::append_dream_cycle_marker`
/// / `Estate::append_supplementary_audit` (in `audit_markers.rs`), and
/// `DrawerStoreCore::append_dream_cycle_marker` in
/// `drawer_store_inmemory.rs` (the actual storage boundary shared by the
/// SQLite, in-memory, and Postgres backends) — cannot drift apart.
pub(crate) mod audit_verbs;

mod canonical_recall_time;

mod conflict_proposals;
mod node_names;
mod chests;
mod containers;
mod room_members;
mod room_members_skipped_warning;
mod capture;
mod capture_batch;
mod capture_batch_rows;
mod seed_wing;
mod capture_tunnel;
mod recall;
mod recall_filter;
mod lineages;
mod recall_traces;
mod consolidation;
mod counts;
mod tunnels;
mod tunnel_lifecycle;
mod listings;
mod diary;
mod kg_facts;
mod drawer_flags;
mod vector_debt;
mod fact_extraction;
mod subject_debt;
mod audit_markers;
mod drawer_scans;
mod fingerprints;
mod get_drawers;
mod bitmap_repair;
mod withdraw;
mod expunge;
mod expunge_audit;
mod dataset_handle;
mod capture_dataset_handle;
mod mutate_support;
mod mutate_at;
mod reanchor_anchor_if;
mod reanchor_at;
mod reanchor_anchor_at;
mod propose;
mod associate;
mod learn;

mod is_hidden_adjective;
pub(crate) use is_hidden_adjective::is_hidden_adjective;

#[cfg(test)]
mod tests;
