//! Typed transcript recall recipe. The balanced composition lives in
//! `shaped_recall`. This module supplies only the strict lower-stage request and
//! exposes its evidence to the operation boundary.

mod run;
mod transcript_head;
mod transcript_pool;
mod transcript_recall_output;
mod transcript_rrf_k;
mod transcript_spans;

pub use run::run;
pub use transcript_head::TRANSCRIPT_HEAD;
pub use transcript_pool::TRANSCRIPT_POOL;
pub use transcript_recall_output::TranscriptRecallOutput;
pub use transcript_rrf_k::TRANSCRIPT_RRF_K;
pub use transcript_spans::TRANSCRIPT_SPANS;

#[cfg(test)]
mod tests;
