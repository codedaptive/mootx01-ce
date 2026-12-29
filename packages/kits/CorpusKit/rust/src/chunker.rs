//! Sentence-aware chunking. Sentence segmentation is delegated to
//! `eidetic_lib::segmenter::sentences`. The default chunk size matches the substrate
//! reference: 800-character target, 100 overlap.

mod chunk;
mod chunk_with_default_hlc;
mod chunker_configuration;
mod split_chunks;
mod split_chunks_with_frontier;
mod stamp_chunks;

pub use chunk::chunk;
pub use chunk_with_default_hlc::chunk_with_default_hlc;
pub use chunker_configuration::ChunkerConfiguration;
pub(crate) use split_chunks::split_chunks;
pub(crate) use split_chunks_with_frontier::split_chunks_with_frontier;
pub(crate) use stamp_chunks::stamp_chunks;
