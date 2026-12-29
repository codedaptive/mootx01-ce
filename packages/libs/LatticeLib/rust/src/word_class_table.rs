// word_class_table.rs — Static noun/verb fast-path table
//
// NOVEL-TOKEN FALLBACK
// The deterministic HMM/Viterbi tagger (`hmm_tag`) is the default novel-token
// path on ALL platforms, including Apple, and is the cross-port baseline.
//
// NLTagger is the opt-in Apple-only path, used only when the estate is
// configured with `NovelTokenTaggerChoice::NlTagger` and the caller passes that
// choice to `word_class_with_tagger`. It has no Rust counterpart (Apple platform
// binding) and is not part of the cross-port conformance gate.
//
// This crate builds on every target, macOS included, and has no NaturalLanguage
// binding on any of them. For novel tokens (not in the table), the Rust path
// calls `word_class::hmm_tag` (integer Viterbi, no floating point). The
// cross-port conformance guarantee: the HMM output is byte-identical across
// ports.
//
// The FDC conformance fixture (`fdc_conformance.json`) and the HMM byte-identity
// gate (`tag_conformance.json` / `lattice_conformance_test.rs`) both verify this.
//
// NOVEL-TOKEN RECORDING
// After classifying a novel token via `hmm_tag`, the result is recorded into
// SHARED_NOVEL_CACHE. The cache is initialized by `fdc_runtime.rs` when the
// bundled artifacts are loaded (stamped with the table version). If the cache
// is not initialized yet (SHARED_NOVEL_CACHE not set), the record call is
// silently skipped.
//
// WRITABLE-ARTIFACT LOAD PRECEDENCE (cookbook §1.3/§2.2)
// The PoolReducer merges novel-token observations into a writable copy of the
// table at `default_table_artifact()`. `load_with_precedence()` checks that
// path first; if a merged artifact is present it is used, otherwise the
// compile-time bundled bytes are the fallback.
//
// LIVE ATOMIC SWAP (cookbook §1.3/§2.2)
// `GLOBAL_TABLE` is the process-wide LIVE-SWAPPABLE holder of the current table
// cache: `RwLock<Arc<WordClassTableCache>>` (std only — no external dep, C-1).
// `fdc_runtime` reconciles and seeds it once via `seed_global_table`. Readers
// (`global_table`, the public `word_class` free fn, and `concept_bag` through
// the matcher) take a brief read-lock, clone the `Arc` out, drop the guard, and
// test membership against the immutable cache — no torn read, readers never
// block each other beyond an `Arc` clone. After `pool_reduce` merges novel
// tokens into the writable artifact, `swap_global_table_from_precedence`
// publishes a new `Arc` under a brief write-lock and bumps `TABLE_VERSION`. The
// running tagger adopts the merged tokens IN-SESSION — no process restart.
// Tagging is deterministic given (input, table-version).

use std::collections::HashSet;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, OnceLock, RwLock};
use serde::Deserialize;

mod bundled_table_version;
mod global_table;
mod load_with_precedence;
mod load_writable_table;
mod seed_global_table;
mod swap_global_table;
mod swap_global_table_from_precedence;
mod table_version;
mod word_class;
mod word_class_no_record;
mod word_class_table_cache;
mod word_class_table_cache_impl;

pub use bundled_table_version::bundled_table_version;
pub use global_table::global_table;
pub use load_with_precedence::load_with_precedence;
pub use load_writable_table::load_writable_table;
pub use seed_global_table::seed_global_table;
pub use swap_global_table::swap_global_table;
pub use swap_global_table_from_precedence::swap_global_table_from_precedence;
pub use table_version::table_version;
pub use word_class::word_class;
pub use word_class_no_record::word_class_no_record;
pub use word_class_table_cache::WordClassTableCache;

/// The parsed word-class table (matches the shared WordClassTable.json schema).
#[derive(Debug, Deserialize)]
pub struct WordClassTable {
    #[serde(rename = "table_version")]
    pub table_version: String,
    #[serde(rename = "min_os_version")]
    pub min_os_version: String,
    #[serde(rename = "snapshot_date")]
    pub snapshot_date: String,
    pub nouns: Vec<String>,
    pub verbs: Vec<String>,
}

/// The compile-time bundled WordClassTable.json bytes (included at build time).
/// Used as the fallback when no writable merged artifact exists.
pub const BUNDLED_TABLE_JSON: &[u8] = include_bytes!(
    "../../Sources/LatticeLib/Resources/WordClassTable.json"
);

// ─── Process-wide LIVE-SWAPPABLE table holder (cookbook §1.3/§2.2) ─────────────

/// The live, swappable process-global table cache. `RwLock<Arc<…>>` so the
/// hot read path (`global_table`) takes only a read-lock + `Arc` clone, while a
/// live swap takes a brief write-lock to publish a new `Arc`. Std-only (C-1: no
/// external `arc-swap`). Lazily seeded on first access from the bundled bytes;
/// `fdc_runtime` overwrites the seed with the precedence-resolved table at
/// startup via `seed_global_table`.
static GLOBAL_TABLE: OnceLock<RwLock<Arc<WordClassTableCache>>> = OnceLock::new();

/// Monotonic live-swap version. 0 is the seed; each successful swap increments.
static TABLE_VERSION: AtomicU64 = AtomicU64::new(0);

fn global_cell() -> &'static RwLock<Arc<WordClassTableCache>> {
    GLOBAL_TABLE.get_or_init(|| {
        // Seed from the bundled bytes. An empty cache (parse failure) is a
        // build error in production but must not panic the holder init.
        let seed = WordClassTableCache::from_json(BUNDLED_TABLE_JSON)
            .unwrap_or_else(|| WordClassTableCache {
                noun_set: HashSet::new(),
                verb_set: HashSet::new(),
            });
        RwLock::new(Arc::new(seed))
    })
}
