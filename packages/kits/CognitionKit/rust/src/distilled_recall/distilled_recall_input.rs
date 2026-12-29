//! The distilled-recall search parameters and their builders.

use context_distill_lib::learned_evidence_compression::{CompressionStrategy, PreservationPolicy};
use locus_kit::filter::Filter;

// MARK: - Input / Output

/// Parameters for one distilled-recall search.
#[derive(Debug, Clone)]
pub struct DistilledRecallInput {
    /// Query text — drives the same BM25 + vector + matrix fusion the
    /// exact-search path runs.
    pub query: String,
    /// Maximum hits to return. Default 20.
    pub limit: usize,
    /// ARIA adjective filter applied by the recall frame. Default:
    /// `Filter::CurrentlyBelieve`.
    pub filter: Filter,
    pub compression_strategy: CompressionStrategy,
    pub target_tokens: Option<usize>,
    /// Maximum whitespace-delimited input words examined by learned compression.
    /// Independent of the model tokenizer/context limit. Default 16384, cap 16384.
    pub compression_work_limit: usize,
    pub preservation_policy: PreservationPolicy,
}

impl DistilledRecallInput {
    /// Build with defaults: limit=20, filter=CurrentlyBelieve.
    pub fn new(query: impl Into<String>) -> Self {
        DistilledRecallInput {
            query: query.into(),
            limit: 20,
            filter: Filter::CurrentlyBelieve,
            compression_strategy: CompressionStrategy::Deterministic,
            target_tokens: None,
            compression_work_limit: 16384,
            preservation_policy: PreservationPolicy::Bounded,
        }
    }

    /// Build with an explicit limit. Filter defaults to CurrentlyBelieve.
    pub fn with_limit(query: impl Into<String>, limit: usize) -> Self {
        DistilledRecallInput {
            query: query.into(),
            limit,
            filter: Filter::CurrentlyBelieve,
            compression_strategy: CompressionStrategy::Deterministic,
            target_tokens: None,
            compression_work_limit: 16384,
            preservation_policy: PreservationPolicy::Bounded,
        }
    }

    pub fn with_compression(mut self, strategy: CompressionStrategy, target_tokens: usize,
        policy: PreservationPolicy) -> Self {
        self.compression_strategy=strategy; self.target_tokens=Some(target_tokens);
        self.preservation_policy=policy; self
    }

    /// Build with an explicit filter. Limit uses the default.
    pub fn with_filter(query: impl Into<String>, filter: Filter) -> Self {
        DistilledRecallInput {
            query: query.into(),
            limit: 20,
            filter,
            compression_strategy: CompressionStrategy::Deterministic,
            target_tokens: None,
            compression_work_limit: 16384,
            preservation_policy: PreservationPolicy::Bounded,
        }
    }
}
