// corpus_provider_counts_store.rs: the module index plus the `CorpusProviderCountsStore` struct, whose private `storage` field the child impl files read.
//! CorpusProviderCountsStore: persistence-kit-backed `corpus_provider_counts` table.
//!
//! Persists a trainable provider's INCREMENTALLY-MAINTAINED statistics
//! ("counts") — the raw accumulated state a distributional provider
//! (RI/LSA) builds from the corpus (vocabulary, document-frequencies,
//! co-occurrence counts, RI context vectors) — as an opaque per-provider blob
//! plus two cheap, queryable trigger columns. Standalone CorpusKit may publish the blob
//! at bounded ingest/reindex boundaries. Attached GLK freezes the published
//! blob between provider publications and records compact canonical-content
//! references; it never copies GLK Drawer text into this lane.
//!
//! Schema (one row per (model_id, model_version)):
//!   corpus_provider_counts (
//!     model_id      TEXT NOT NULL,
//!     model_version TEXT NOT NULL,
//!     counts        BLOB NOT NULL,    -- opaque per-provider serialized counts
//!     doc_count     INTEGER NOT NULL, -- durable monotonic document anchor
//!     vocab_size    INTEGER NOT NULL, -- durable monotonic vocabulary anchor
//!     updated_at    TIMESTAMP NOT NULL, -- TEXT ISO8601 at SQLite layer; never REAL
//!     ext           JSON              -- forward-compat slot; nullable
//!   )  PRIMARY KEY (model_id, model_version)
//!
//! `doc_count`/`vocab_size` are durable live anchors committed with attached
//! reference admission. Between publications they intentionally need not equal
//! the frozen blob's internal summary. NOT append-only: an incremental update
//! UPSERTs the row in place. Layering: core `corpus-kit`, depends only on
//! persistence-kit; never depends on `corpus-kit-providers` (counts bytes opaque).

use persistence_kit::Storage;
use std::sync::Arc;
#[cfg(test)]
use persistence_kit::{StorageRow, TypedValue};

// The row types, the invalidation sentinel and its predicate.
mod persisted_counts;
pub use persisted_counts::PersistedCounts;
mod counts_growth_anchor;
pub use counts_growth_anchor::CountsGrowthAnchor;
mod persisted_counts_reference;
pub use persisted_counts_reference::PersistedCountsReference;
pub(crate) mod invalidate_all_counts_into;
mod invalidated_counts_sentinel;
pub use invalidated_counts_sentinel::INVALIDATED_COUNTS_SENTINEL;
mod is_invalidated_counts;
pub use is_invalidated_counts::is_invalidated_counts;

// The reference row `ext` format and the row decoders the reads share.
mod reference_ext;
use reference_ext::reference_ext;
mod reference_ext_codec;
use reference_ext_codec::{decode_reference_ext, growth_reference_ext, SUBSUMED_REFERENCE_EXT};
mod decode_reference;
use decode_reference::decode_reference;
mod decode_updated_at_millis;
use decode_updated_at_millis::decode_updated_at_millis;

// `impl CorpusProviderCountsStore`, by concern.
mod schema_declaration;
mod model_int;
mod new;
mod retired_legacy_counts;
mod upsert;
mod persist_counts_into;
mod restore_counts;
mod restore_misses;
mod has_counts_row;
mod replace_term_payloads_into;
mod load_term_payloads;
mod delete_term_payloads_into;
mod vocab;
mod load;
mod growth_anchor;
mod counts_row_key;
mod upsert_reference_into;
mod reference_lookup;
mod references_for;
mod update_anchors_into;
mod references;
mod delete_references;
mod delete_all;

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// This store persists and returns opaque counts bytes produced by the
// provider's own serializer. Upgrade-only owner entries use a separate frozen
// codec-one validator to prove deletion ownership; runtime reads stay opaque.
// ─────────────────────────────────────────────────────────────────

/// Storage for a trainable embedding provider's maintained counts.
///
/// One row per (model_id, model_version). `upsert` writes/replaces it; `load`
/// reads the full row; `growth_anchor` also reads the full row, keeps only the
/// doc/vocab counts for the retrain trigger, and does not deserialize the counts
/// blob; `delete_all` wipes every row. Runtime reads keep bytes
/// opaque; the explicit upgrade entries validate frozen retired ownership only.
pub struct CorpusProviderCountsStore {
    storage: Arc<dyn Storage>,
}

#[cfg(test)]
#[path = "persisted_counts_reference_flags_tests.rs"]
mod persisted_counts_reference_flags_tests;
