//! `ModelPartitionEntry`: one run of slots that all hold one model.

/// Model partition: a run of consecutive slots that all hold `model_id`.
///
/// The runs of an array tile its slots in slot order: the first run starts at
/// slot 0, each run starts where the previous one ends, the last ends at
/// `count`, and two neighbouring runs never share a model (they would be one
/// run). A model's slots are the union of its runs. An array built or compacted
/// from a record list has one run per model; each append adds at most one run
/// per model, and the store compacts when the run count says the layout has
/// scattered (`ResidentVectorArray::is_fragmented`). Tombstoned slots stay
/// inside their run and are skipped by the scan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelPartitionEntry {
    pub model_id: String,
    /// Inclusive start index within the array.
    pub start: usize,
    /// Exclusive end index (one past the last slot of the run).
    pub end: usize,
}

impl ModelPartitionEntry {
    pub fn new(model_id: impl Into<String>, start: usize, end: usize) -> Self {
        ModelPartitionEntry {
            model_id: model_id.into(),
            start,
            end,
        }
    }

    pub fn range(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }
}
