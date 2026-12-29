// index_state_operational.rs: the module index of the `corpus_index_state` operational bitmap: its layout, bit constants and accessors.
//! Operational bitmap layout and accessors for `corpus_index_state`.
//!
//! ## Bit layout
//!
//! bit  0     removed            — content is soft-deleted; derived state cleared.
//! bit  1     has_dense_text     — corpus_documents.dense_text IS NOT NULL.
//! bit  2     lexically_indexed  — BM25 checkpoint exists for this content.
//! bit  3     RESERVED           — passages.
//! bits 4–11  coverage_mask      — 8-bit slot mask; bit (4+K) = slot K covered.
//! bits 12–15 basis_generation   — 4-bit global-generation stamp; mismatch = uncovered.
//! bit  16    shared_rows_retained — tombstone whose vector rows a shared family kept.
//! bits 17–63 RESERVED           — growth reserve.
//!
//! ## Coverage mask registry (model_id → bit offset K)
//!
//! K=0  corpus-ri-v1         (RandomIndexing)
//! K=1  corpus-ppmi-v1       (PPMI — retired family; the bit stays reserved)
//! K=2  corpus-lsa-v1        (LSA)
//! K=3  corpus-nmf-v1        (NMF — retired family; the bit stays reserved)
//! K=4  corpus-fdc-v1        (FDC — retired family; the bit stays reserved)
//! K=5  corpus-deterministic (Deterministic / FloatSimHash)
//! K=6  RESERVED (never assigned)
//! K=7  RESERVED (nlEmbedding / nlContextual)

/// The bit constants and the feed-cursor sentinel bitmap. Lives in `index_state_operational/bit_constants.rs`.
mod bit_constants;
pub use bit_constants::{
    FEED_CURSOR_BITMAP, INDEX_BIT_HAS_DENSE_TEXT, INDEX_BIT_LEXICALLY_INDEXED, INDEX_BIT_REMOVED,
    INDEX_BIT_SHARED_ROWS_RETAINED, INDEX_COVERAGE_MASK, INDEX_COVERAGE_MASK_SHIFT,
    INDEX_COVERAGE_MASK_WIDTH, INDEX_GENERATION_MASK, INDEX_GENERATION_MODULUS,
    INDEX_GENERATION_SHIFT, INDEX_GENERATION_WIDTH,
};

/// The coverage-mask registry. Lives in `index_state_operational/coverage_mask_bit_offset.rs`.
mod coverage_mask_bit_offset;
pub use coverage_mask_bit_offset::coverage_mask_bit_offset;

// MARK: - CorpusIndexState accessor helpers
//
// These are free functions that operate on the `operational_bitmap: i64`
// field of a CorpusIndexState. Rust does not have extension methods on foreign
// types; callers pass `state.operational_bitmap` directly.
// Each accessor and builder lives in `index_state_operational/<name>.rs`.
mod is_removed;
mod has_dense_text;
mod is_lexically_indexed;
mod is_shared_rows_retained;
mod coverage_mask;
mod basis_generation;
mod is_fully_covered;
mod setting_coverage_slot;
mod clearing_coverage_and_generation;
mod fresh_checkpoint_bitmap;
mod soft_removed_bitmap;
pub use is_removed::is_removed;
pub use has_dense_text::has_dense_text;
pub use is_lexically_indexed::is_lexically_indexed;
pub use is_shared_rows_retained::is_shared_rows_retained;
pub use coverage_mask::coverage_mask;
pub use basis_generation::basis_generation;
pub use is_fully_covered::is_fully_covered;
pub use setting_coverage_slot::setting_coverage_slot;
pub use clearing_coverage_and_generation::clearing_coverage_and_generation;
pub use fresh_checkpoint_bitmap::fresh_checkpoint_bitmap;
pub use soft_removed_bitmap::soft_removed_bitmap;
