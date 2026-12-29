// chunk.rs: `chunk`, segmentation plus stamps from a caller-owned generator.

use super::{split_chunks, stamp_chunks, ChunkerConfiguration};
use crate::chunk::Chunk;
use crate::error::CorpusKitResult;
use substrate_types::hlc::HLCGenerator;

/// Split text into chunks per the configuration. Each chunk
/// carries the source identifier, the character start offset, and
/// an HLC tag assigned in order from `hlc_generator`.
///
/// `now_millis` is supplied by the caller (test-time
/// determinism); production callers pass the current Unix epoch
/// in milliseconds. A `now_millis` below zero is clamped to 0
/// before it reaches the generator. The HLC generator advances on
/// each chunk emission.
///
/// Stamps fit the packed HLC's 16-bit logical field: a stamp whose
/// logical count would pass 65535 is carried instead, re-basing the
/// generator to `(physical + 1, 0)` and emitting that stamp.
///
/// Returns `CorpusKitError::CounterExhausted` when that carry would need
/// physical time past `i64::MAX`. The caller's generator is then left as it
/// was and no chunk is returned.
pub fn chunk(
    text: &str,
    source_id: &str,
    config: ChunkerConfiguration,
    hlc_generator: &mut HLCGenerator,
    now_millis: i64,
) -> CorpusKitResult<Vec<Chunk>> {
    let mut chunks = split_chunks(text, source_id, config);
    stamp_chunks(&mut chunks, hlc_generator, now_millis)?;
    Ok(chunks)
}
