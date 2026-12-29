//! `ResidentVectorArray`: the packed fixed-stride array, its `Clone` and the
//! test-only clone counter.

use super::*;

/// Packed in-memory array of vectors for one lane.
///
/// All slots have the same kind and stride (byte width per vector):
/// - Binary: stride = 32 (256 bits = 4 × u64)
/// - Float32: stride = dim × 4
/// - Int8: stride = dim × 1
#[derive(Debug)]
pub struct ResidentVectorArray {
    pub kind: VectorKind,
    /// Byte count per vector slot.
    pub stride: usize,
    /// Total number of allocated vector slots, including tombstoned slots.
    ///
    /// This is the slot count of the storage block, NOT the live record
    /// count. After tombstoning, some slots are logically deleted but still
    /// occupy space in storage until compaction. Use `live_count()` to get
    /// the number of non-tombstoned slots; stale detection compares
    /// live_count() against the table's serving-generation binary-row count.
    pub count: usize,
    /// Raw bytes: count × stride. storage.len() == count * stride.
    pub storage: Vec<u8>,
    /// Key for each slot. keys.len() == count.
    pub keys: Vec<VectorRecordKey>,
    /// The run table: model runs tiling the slots in slot order (see
    /// `ModelPartitionEntry`). Always equal to `build_partitions(&keys)`.
    pub model_partitions: Vec<ModelPartitionEntry>,
    /// Tombstone bitset. tombstones.len() == (count + 63) / 64.
    /// Bit `i % 64` of `tombstones[i / 64]` is 1 when slot `i` is
    /// logically deleted.
    pub tombstones: Vec<u64>,
}

/// A full clone copies every buffer. Under `cfg(test)` each clone is counted
/// per thread (`array_clone_count`), so a test can assert that a path which
/// must not copy the resident array (an append) did not.
impl Clone for ResidentVectorArray {
    fn clone(&self) -> Self {
        #[cfg(test)]
        ARRAY_CLONES.with(|c| c.set(c.get() + 1));
        ResidentVectorArray {
            kind: self.kind,
            stride: self.stride,
            count: self.count,
            storage: self.storage.clone(),
            keys: self.keys.clone(),
            model_partitions: self.model_partitions.clone(),
            tombstones: self.tombstones.clone(),
        }
    }
}

#[cfg(test)]
thread_local! {
    /// Clones of any `ResidentVectorArray` made on this thread.
    static ARRAY_CLONES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whole-array clones made on the calling thread so far (test seam).
#[cfg(test)]
pub(crate) fn array_clone_count() -> usize {
    ARRAY_CLONES.with(|c| c.get())
}
