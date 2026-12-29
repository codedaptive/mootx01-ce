//! `ResidentArrayStore`: construction and the read accessors.

use super::*;

impl ResidentArrayStore {
    /// Create or open a store backed by `sidecar_path`.
    ///
    /// The in-memory array is empty until `load()` is called.
    pub fn new(
        sidecar_path: impl Into<PathBuf>,
        kind: VectorKind,
        stride: usize,
        compaction_threshold: f64,
    ) -> Self {
        ResidentArrayStore {
            sidecar_path: sidecar_path.into(),
            compaction_threshold,
            cell: ResidentCell::new(ResidentVectorArray::empty(kind, stride)),
            generation_stamp: GenerationStamp::new(),
            sidecar_write_count: 0,
            is_dirty: false,
            key_index: None,
        }
    }

    /// The cell that owns the resident array, for a `BruteForceIndex` to
    /// `follow` instead of holding a snapshot.
    pub fn resident_cell(&self) -> &ResidentCell {
        &self.cell
    }

    /// The array's kind and stride (fixed for the store's lifetime).
    pub(super) fn kind_and_stride(&self) -> (VectorKind, usize) {
        let a = self.cell.read();
        (a.kind, a.stride)
    }

    /// The serving-generation registry the current array was built under
    /// (the header stamp after `load`, the caller's map after `rebuild_from`).
    pub fn generation_stamp(&self) -> &GenerationStamp {
        &self.generation_stamp
    }

    /// Number of on-disk sidecar writes performed in this store's lifetime.
    /// Test instrumentation only (see field doc).
    pub fn sidecar_write_count(&self) -> usize {
        self.sidecar_write_count
    }

    /// True when the in-memory array has unflushed write-behind mutations.
    pub fn is_dirty(&self) -> bool {
        self.is_dirty
    }

    /// Convenience: binary lane store (stride = 32).
    pub fn new_binary(sidecar_path: impl Into<PathBuf>) -> Self {
        Self::new(sidecar_path, VectorKind::Binary, 32, DEFAULT_COMPACTION_THRESHOLD)
    }
}
