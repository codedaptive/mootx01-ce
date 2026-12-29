// stamp_chunks.rs: `stamp_chunks`, ordered stamps committed only when every chunk got one.

use crate::chunk::Chunk;
use crate::error::CorpusKitResult;
use substrate_types::hlc::{HLCGenerator, HLC};

/// Assign ordered stamps from a caller-owned generator. The stamps are allocated
/// on a copy that replaces the caller's generator only when every chunk got one,
/// so a refusal leaves the generator as it was. The estate clock does not use
/// this: it keeps its own generator and commits it the same way.
pub(crate) fn stamp_chunks(chunks: &mut [Chunk], generator: &mut HLCGenerator, now: i64) -> CorpusKitResult<()> {
    let mut next = generator.clone();
    let stamps = chunks.iter()
        .map(|_| crate::estate_clock::send_packed_hlc(&mut next, now))
        .collect::<CorpusKitResult<Vec<HLC>>>()?;
    *generator = next;
    for (chunk, stamp) in chunks.iter_mut().zip(stamps) { chunk.hlc = stamp; }
    Ok(())
}
