//! `BruteForceIndex`: construction.

use super::*;

impl BruteForceIndex {
    /// Create an empty index for the binary lane (stride = 32 bytes).
    pub fn new() -> Self {
        BruteForceIndex {
            array: ResidentVectorArray::empty(VectorKind::Binary, 32),
            followed: None,
            slot_map_generation: 0,
            live_slots_by_item: None,
            slot_map_build_count: 0,
        }
    }
}
