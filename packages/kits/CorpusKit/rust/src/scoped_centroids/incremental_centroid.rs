// incremental_centroid.rs: `IncrementalCentroid`, a container's additive state in one encoder space.

use super::{CentroidContribution, ContainerCentroidError, SourceSetDigest};

/// The additive state of one container in one encoder vector space: a running
/// sum and span count, plus the member count and an order-independent digest
/// of the members (`SourceSetDigest` over `"<source_id>:<revision>"`). It does
/// not hold the members: each member's `CentroidContribution` is stored by the
/// caller in its own keyed row, so folding a batch costs the batch, not the
/// container. A space includes the scoped model identity, generation,
/// representation and slot, never just dimension.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncrementalCentroid {
    pub space_id: String, pub sum: Vec<f32>, pub count: usize,
    pub members: SourceSetDigest, pub needs_rebuild: bool,
}
impl IncrementalCentroid {
    pub fn new(space_id: String, dimension: usize) -> Self {
        Self { space_id, sum: vec![0.0; dimension], count: 0, members: SourceSetDigest::default(), needs_rebuild: false }
    }
    /// Distinct member sources: the privacy floor counts these, not spans.
    pub fn source_count(&self) -> usize { self.members.count }
    pub fn publishable(&self) -> bool {
        !self.needs_rebuild && self.source_count() >= 3 && self.count > 0 && !self.sum.is_empty() && self.sum.iter().all(|v| v.is_finite())
    }
    pub fn mean(&self) -> Vec<f32> { if self.count == 0 { vec![] } else { self.sum.iter().map(|v| *v / self.count as f32).collect() } }
    /// Order-independent identity of the member set in this space: changes
    /// whenever a member joins, leaves or changes revision, and is the same
    /// for the same members however they were folded.
    pub fn revision(&self) -> String { self.members.revision(&self.space_id) }
    /// Add a source that is not currently a member. Returns the contribution
    /// to persist for it, or `None` when `vectors` is empty (nothing added).
    /// An error leaves the state unchanged.
    pub fn add(&mut self, source_id: &str, space_id: &str, revision: String, vectors: &[Vec<f32>],
        value_revision: String) -> Result<Option<CentroidContribution>, ContainerCentroidError> {
        if space_id != self.space_id { return Err(ContainerCentroidError::IncompatibleSpace); }
        if vectors.is_empty() { return Ok(None); }
        let mut next_sum = self.sum.clone();
        for vector in vectors {
            if vector.is_empty() || vector.len() != self.sum.len() { return Err(ContainerCentroidError::IncompatibleSpace); }
            if !vector.iter().all(|v| v.is_finite()) { return Err(ContainerCentroidError::InvalidVector); }
            for (target, value) in next_sum.iter_mut().zip(vector) { *target += value; }
        }
        if !next_sum.iter().all(|v| v.is_finite()) { return Err(ContainerCentroidError::InvalidVector); }
        self.sum = next_sum; self.count += vectors.len();
        self.members.insert(&format!("{source_id}:{revision}"));
        Ok(Some(CentroidContribution { revision, count: vectors.len(), value_revision }))
    }
    /// Remove a member, given the contribution the caller stored for it. The
    /// sum is subtracted only when the caller's live inputs (`known_sum`,
    /// `known_count`, `known_revision`) are exactly what was added; otherwise
    /// the sum can no longer be trusted and `needs_rebuild` is set. The count
    /// and member digest always update, so the state stays consistent with
    /// its stored members either way.
    pub fn remove(&mut self, source_id: &str, contribution: &CentroidContribution,
        known: Option<(&[f32], usize, &str)>) {
        match known {
            Some((sum, count, revision)) if sum.len() == self.sum.len() && count == contribution.count
                && revision == contribution.value_revision => {
                for (value, known) in self.sum.iter_mut().zip(sum) { *value -= known; }
            }
            _ => self.needs_rebuild = true,
        }
        self.count = self.count.saturating_sub(contribution.count);
        self.members.remove(&format!("{source_id}:{}", contribution.revision));
        // An empty state is exact again: nothing left to be wrong about.
        if self.count == 0 || self.members.count == 0 {
            self.sum.fill(0.0); self.count = 0; self.needs_rebuild = false;
        }
    }
}
