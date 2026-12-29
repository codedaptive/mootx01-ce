// stamps.rs: `EstateClocks` chunk and queue stamps.

use super::{send_packed_hlc, EstateClocks};
use crate::{chunk::Chunk, error::{CorpusKitError, CorpusKitResult}, send_hlc::send_hlc};
use substrate_types::hlc::{HLCGenerator, HLC};

impl EstateClocks {
    pub(crate) fn stamp_chunks(&self, chunks: &mut [Chunk], now: i64) -> CorpusKitResult<()> {
        let stamps = self.chunk_stamps(chunks.len(), now)?;
        for (chunk, stamp) in chunks.iter_mut().zip(stamps) { chunk.hlc = stamp; }
        Ok(())
    }

    /// One stamp from the chunk clock at `now`, drawn exactly as a one-chunk `stamp_chunks`
    /// draws it. The expunge stamps its erasure record with it, so the record and the chunks
    /// it covers are ordered by the same clock (S-218 item 3).
    pub(crate) fn chunk_stamp(&self, now: i64) -> CorpusKitResult<HLC> {
        self.chunk_stamps(1, now)?
            .pop()
            .ok_or_else(|| CorpusKitError::InvalidConfiguration("chunk clock returned no stamp".into()))
    }

    /// `count` consecutive chunk-clock stamps at `now`.
    fn chunk_stamps(&self, count: usize, now: i64) -> CorpusKitResult<Vec<HLC>> {
        let mut clock = self.chunk.lock().map_err(|_| CorpusKitError::StoreUnavailable("chunk clock lock poisoned".into()))?;
        let seed = clock.seed.ok_or_else(|| CorpusKitError::InvalidConfiguration("chunk clock has no storage seed".into()))?;
        // Empty calls require a completed seed read and stamp nothing.
        if count == 0 { return Ok(Vec::new()); }
        // Allocate on a copy and commit only when every stamp fits: exhaustion
        // leaves the clock and the chunks as they were, and the lock unpoisoned.
        let mut generator = match (&clock.generator, seed) {
            (Some(generator), _) => generator.clone(),
            (None, None) => HLCGenerator::new(1),
            (None, Some(seed)) => HLCGenerator::with_state(1, seed.physical_time, seed.logical_count),
        };
        let stamps = (0..count)
            .map(|_| send_packed_hlc(&mut generator, now))
            .collect::<CorpusKitResult<Vec<HLC>>>()?;
        clock.generator = Some(generator);
        Ok(stamps)
    }

    pub(crate) fn queue_stamp(&self, now: i64) -> CorpusKitResult<HLC> {
        let mut generator = self.queue.lock().map_err(|_| CorpusKitError::StoreUnavailable("queue clock lock poisoned".into()))?;
        // QueueKit stores all logical bits; carrying would change the engine work instant.
        // The generator refuses only at its top, and a refusal leaves it unchanged.
        send_hlc(&mut generator, now)
    }
}
