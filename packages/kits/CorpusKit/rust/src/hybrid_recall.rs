//! Hybrid retrieval: vector kNN and BM25 keyword scoring, fused via Reciprocal Rank Fusion (RRF).
//!
//! The two-lane RRF is delegated to `engine::fusion::fuse`. `recall` builds per-lane
//! ranked lists and raw-score maps, then calls `fuse`.
//!
//! Telemetry: `report!` calls (IntellectusLib) sit at the operation boundary, after the
//! result is assembled, so they cannot change the ranking. `recall` reads
//! SystemTime::now() for start_ts and end_ts and builds model_tag before the `report!`
//! calls; the disabled-monitoring path does not short-circuit these steps.
//!
//! The keyword lane uses `InvertedIndexStore` (SQLite-backed). `default_keyword_tokens`
//! is the canonical tokenizer, matching the vocabulary used at ingest time.

mod hybrid_recall_configuration;
mod recall;

pub use hybrid_recall_configuration::HybridRecallConfiguration;
pub use recall::recall;
