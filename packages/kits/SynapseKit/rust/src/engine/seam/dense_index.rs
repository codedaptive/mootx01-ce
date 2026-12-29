//! `DenseIndex`: the seam trait every dense index implements.

use super::*;

/// Seam trait for dense vector indexes.
///
/// All methods take the probe as a `VectorPayload` so that the
/// implementation can dispatch on `kind` without the caller needing to
/// know whether the index is binary or float.
pub trait DenseIndex: Send + Sync {
    /// The kind of index this implementation is.
    fn kind(&self) -> IndexKind;

    /// Build or rebuild the index from the given vectors and keys.
    /// The slices must have the same length.
    fn build(
        &mut self,
        vectors: &[VectorPayload],
        keys: &[VectorRecordKey],
    ) -> Result<(), SynapseKitError>;

    /// Search for the `k` nearest neighbours of `probe`.
    fn search(
        &self,
        probe: &VectorPayload,
        metric: DenseMetric,
        k: usize,
        filter: Option<&MetadataFilter>,
    ) -> Result<Vec<DenseHit>, SynapseKitError>;

    /// Incrementally add a single vector. May require a rebuild call
    /// before the added vector appears in search results (implementation
    /// dependent).
    fn add(
        &mut self,
        key: VectorRecordKey,
        vector: VectorPayload,
    ) -> Result<(), SynapseKitError>;

    /// Mark a key as deleted. The implementation may defer compaction.
    fn remove(&mut self, key: &VectorRecordKey) -> Result<(), SynapseKitError>;
}
