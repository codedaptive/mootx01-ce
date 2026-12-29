// distillation_pipeline/distillation_input_impl.rs
//
// Inherent impl of `DistillationInput`: its constructor and size.

use super::DistillationInput;

impl DistillationInput {
    pub fn new(
        memory_contents: Vec<String>,
        memory_timestamps: Option<Vec<f64>>,
        cluster_id: impl Into<String>,
        source_ids: Vec<String>,
    ) -> Self {
        Self {
            memory_contents,
            memory_timestamps,
            cluster_id: cluster_id.into(),
            source_ids,
        }
    }

    /// Number of memories in the cluster.
    pub fn m(&self) -> usize {
        self.memory_contents.len()
    }
}
