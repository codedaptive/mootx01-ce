//! Weighted inverted index with item-id-ordered posting lists, WAND and Block-Max WAND
//! (BMW) exact top-k retrieval.
//!
//! Sparse engine: SPLADE-style impact lists, generalized to any weighting scheme.
//! Section references (§n) are to the retrieval algorithm spec.
//!
//! Design contract:
//! - Postings in each term list are sorted by item_id ascending (WAND
//!   pivoting invariant, §2.1).
//! - All impacts are i32 quantized integers (QUANT_SCALE=100,
//!   round-half-to-even). No float arithmetic on the query path (§2.2).
//! - WAND and BMW both return the EXACT same top-k as exhaustive DAAT
//!   full-scan. Interchangeable in result (§2.5).
//! - Universal tie-break: equal scores → smaller item_id wins (§0.3).
//! - Inside the index an item id is a dense ordinal (`ItemOrdinal`, its rank
//!   in item_id order, assigned at build), so the query path compares
//!   integers; item ids appear only at the boundary (the admission predicate
//!   and the returned hits). In this module's comments, current / pivot ids name
//!   these ordinals.

mod algorithm;
mod block_max_wand;
mod bm25_term_scorer;
mod block_size;
#[cfg(test)]
mod cursor_counters;
mod cursor_order;
mod exhaustive_scan;
mod index_build;
mod item_ordinal;
mod ordinal_posting;
mod pivot;
mod posting_cursor;
mod posting_cursor_blocks;
mod quant_scale;
#[cfg(test)]
mod query_work;
mod top_k;
mod top_k_heap;
mod wand;

use item_ordinal::ItemOrdinal;
pub(crate) use ordinal_posting::OrdinalPosting;
pub(crate) use posting_cursor::PostingCursor;
pub(crate) use bm25_term_scorer::BM25TermScorer;
use std::collections::HashMap;

pub use algorithm::Algorithm;
pub use block_size::BLOCK_SIZE;
pub use quant_scale::QUANT_SCALE;

// MARK: — InvertedIndex

/// Weighted impact-ordered inverted index.
///
/// All impacts are i32 (quantized). All scoring arithmetic is integer-only.
pub struct InvertedIndex {
    /// ordinal → item id: every item in the index, item_id ascending, so an
    /// item's ordinal is its rank in string order. Hits map back through it.
    item_ids: Vec<String>,
    /// term_id → postings by ordinal (ordinal ascending, i.e. item_id ascending).
    sorted_postings: HashMap<u32, Vec<OrdinalPosting>>,
    /// term_id → global max impact.
    global_max_impact: HashMap<u32, i32>,
    /// term_id → per-block max impacts.
    block_max_impacts: HashMap<u32, Vec<i32>>,
    /// term_id → per-block last ordinal.
    block_last_ordinals: HashMap<u32, Vec<ItemOrdinal>>,
    /// Total document count (stored for persistence).
    pub num_docs: usize,
}

#[cfg(test)]
mod heap_tests;

#[cfg(test)]
mod cursor_tests;
