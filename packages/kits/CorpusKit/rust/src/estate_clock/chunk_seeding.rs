// chunk_seeding.rs: `EstateClocks` chunk-clock seeding from storage and raising to a floor.

use super::{select_chunk_seed, EstateClocks};
use crate::{bundle_store::BundleStore, erasure_store::CorpusErasureStore, error::{CorpusKitError, CorpusKitResult}};
use substrate_types::hlc::{HLCGenerator, HLC};

impl EstateClocks {
    /// Seed the chunk clock from storage when it has not been seeded yet. The seed is
    /// `select_chunk_seed` over every `chunks` row AND every `corpus_erasures` row, so a
    /// clock opened over an estate that holds an erasure never mints a stamp at or below it
    /// (SPEC § 13.1: a later ingest is a later stamp).
    pub(crate) fn seed_chunks(&self, store: &BundleStore, erasures: &CorpusErasureStore) -> CorpusKitResult<()> {
        let unseeded = self.chunk.lock().map_err(|_| CorpusKitError::StoreUnavailable("chunk clock lock poisoned".into()))?.seed.is_none();
        if unseeded {
            // No clock or registry lock is held during storage access. First seed to land wins.
            // The chunk maximum is already a `select_chunk_seed` result, and the selection is a
            // per-row filter followed by a max, so selecting over it and the erasure rows equals
            // selecting over the union of both tables.
            let chunks = store.latest_hlc()?.map(|seed| (seed.physical_time, seed.logical_count));
            let seed = select_chunk_seed(chunks.into_iter().chain(erasures.seed_rows()?))
                .map(|(physical, logical)| HLC::new(physical, logical, 1));
            self.install_seed(seed)?;
        }
        Ok(())
    }

    /// Raise the chunk clock to at least `floor`, so no later chunk stamp is at or below it: a
    /// stored erasure stamp on receipt (SPEC § 13.1), or the greatest held chunk stamp of a
    /// source before `Corpus::expunge` mints its erasure (SPEC § 13.1). Unseeded: the floor is
    /// remembered and `install_seed` takes the greater of the storage seed and it (SPEC § 13.1),
    /// so a floor that the storage does not hold (a raise inside a block that rolled back)
    /// still applies. Pending (seed read, nothing stamped): the seed becomes the greater of the
    /// seed and `floor`. Ready: the generator's last (physical, logical) becomes the greater of
    /// the two. Compared on (physical, logical), as the seed is; the floor's node is not an
    /// input, and the next stamp is strictly after the raised state. A raise never lowers the
    /// clock: every state's result is a maximum that includes the current state.
    pub(crate) fn raise_chunks(&self, floor: HLC) -> CorpusKitResult<()> {
        let mut clock = self.chunk.lock().map_err(|_| CorpusKitError::StoreUnavailable("chunk clock lock poisoned".into()))?;
        let floor = (floor.physical_time, floor.logical_count);
        let Some(seed) = clock.seed else {
            clock.pending_floor = select_chunk_seed(clock.pending_floor.into_iter().chain([floor]));
            return Ok(());
        };
        match clock.generator.as_mut() {
            Some(generator) => {
                let last = generator.current_time();
                let current = (last.physical_time, last.logical_count);
                // The generator's state is never negative, so the selection keeps it or a greater pair.
                if let Some(raised) = select_chunk_seed([current, floor]) {
                    if raised != current {
                        *generator = HLCGenerator::with_state(generator.node_id, raised.0, raised.1);
                    }
                }
            }
            None => {
                let current = seed.map(|seed| (seed.physical_time, seed.logical_count));
                let raised = select_chunk_seed(current.into_iter().chain([floor]));
                clock.seed = Some(raised.map(|(physical, logical)| HLC::new(physical, logical, 1)));
            }
        }
        Ok(())
    }

    /// Install the storage seed when none is installed yet. The installed seed is the greater
    /// (by `select_chunk_seed`) of `seed` and any floor raised while the clock was unseeded.
    pub(super) fn install_seed(&self, seed: Option<HLC>) -> CorpusKitResult<()> {
        let mut clock = self.chunk.lock().map_err(|_| CorpusKitError::StoreUnavailable("chunk clock lock poisoned".into()))?;
        if clock.seed.is_none() {
            let floor = clock.pending_floor.take();
            let persisted = seed.map(|seed| (seed.physical_time, seed.logical_count));
            clock.seed = Some(match floor {
                None => seed,
                Some(floor) => select_chunk_seed(persisted.into_iter().chain([floor]))
                    .map(|(physical, logical)| HLC::new(physical, logical, 1)),
            });
        }
        Ok(())
    }
}
