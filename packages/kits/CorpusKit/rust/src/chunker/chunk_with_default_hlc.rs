// chunk_with_default_hlc.rs: `chunk_with_default_hlc`, chunking with a fresh node-1 generator.

use super::{chunk, ChunkerConfiguration};
use crate::chunk::Chunk;
use crate::error::CorpusKitResult;
use substrate_types::hlc::HLCGenerator;

/// Chunk a caller-owned whole sequence (preview or test) with a fresh node-1
/// generator. Never use this per-call clock for paths persisting estate chunks.
pub fn chunk_with_default_hlc(
    text: &str,
    source_id: &str,
    config: ChunkerConfiguration,
    now_millis: i64,
) -> CorpusKitResult<Vec<Chunk>> {
    let mut hlc_generator = HLCGenerator::new(1);
    chunk(text, source_id, config, &mut hlc_generator, now_millis)
}
