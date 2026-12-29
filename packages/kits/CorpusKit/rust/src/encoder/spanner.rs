//! Deterministic span windowing shared by the `spanEncode` duty (which
//! encodes) and the recall rerank stage (which renders the best span).
//! Both ports implement the identical rule and are pinned by the shared
//! fixture `SynapseKit/Tests/Fixtures/encoder/spanner_vectors.json`.

mod spans;
mod word_ranges;
mod words;

pub use spans::spans;
pub use word_ranges::word_ranges;
pub use words::words;
