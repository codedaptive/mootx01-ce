// split_chunks_with_frontier.rs: `split_chunks_with_frontier`, segmentation for an estate incarnation.

use super::{split_chunks, ChunkerConfiguration};
use crate::chunk::Chunk;
use substrate_types::hlc::HLC;

/// Segmentation for an estate incarnation; preview chunking keeps the no-frontier name.
pub(crate) fn split_chunks_with_frontier(
    text: &str, source_id: &str, config: ChunkerConfiguration, frontier: Option<HLC>,
) -> Vec<Chunk> {
    let mut chunks = split_chunks(text, source_id, config);
    for chunk in &mut chunks {
        chunk.id = Chunk::derive_id_with_erasure_frontier(source_id, chunk.start_offset, &chunk.text, frontier);
    }
    chunks
}
