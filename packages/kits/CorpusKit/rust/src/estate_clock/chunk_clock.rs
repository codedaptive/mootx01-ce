// chunk_clock.rs: `ChunkClock`, the chunk clock's seed, generator and pending floor.

use substrate_types::hlc::{HLCGenerator, HLC};

pub(super) struct ChunkClock {
    // None means the storage seed has not been read; Some(None) is an empty estate.
    pub(super) seed: Option<Option<HLC>>,
    pub(super) generator: Option<HLCGenerator>,
    // The greatest (physical, logical) floor raised before the seed was read. `install_seed`
    // folds it into the seed and clears it, so a raise that lands before the storage seed (an
    // erasure applied inside a block that rolled back, or one a peer sent before any Corpus
    // opened over the storage) is not lost (SPEC § 13.1).
    pub(super) pending_floor: Option<(i64, i32)>,
}
