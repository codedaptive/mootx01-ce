mod bounds_are_exact;
mod score;
mod idf;
mod impact;
mod impact_bound;
mod bm25_parameters;
mod bm25_weighting_impl;
mod quantize_impact;
mod term_freq_table;

// The unit tests (`tests.rs`) reach these through `use super::*`.
#[cfg(test)]
use crate::engine::inverted_index::QUANT_SCALE;
#[cfg(test)]
use std::collections::HashMap;

pub use bm25_parameters::BM25Parameters;
pub use quantize_impact::quantize_impact;
pub use term_freq_table::TermFreqTable;

// MARK: — BM25Weighting

/// BM25 weighting: build an `InvertedIndex` with quantized BM25 impacts.
pub struct BM25Weighting;

#[cfg(test)]
mod tests;
