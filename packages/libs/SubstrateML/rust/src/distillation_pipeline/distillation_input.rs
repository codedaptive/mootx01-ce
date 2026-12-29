// distillation_pipeline/distillation_input.rs
//
// `DistillationInput`: the pipeline's input cluster.

// MARK: - Input / Output types

/// Input to the five-stage distillation pipeline.
#[derive(Debug, Clone)]
pub struct DistillationInput {
    /// Raw text content of each memory in the cluster.
    pub memory_contents: Vec<String>,
    /// Optional timestamps as Unix epoch seconds (f64). None means uniform weighting.
    pub memory_timestamps: Option<Vec<f64>>,
    /// UUID of the cluster being distilled (written to lineage_id on the factoid drawer).
    pub cluster_id: String,
    /// UUIDs of the source memory drawers (for provenance chain).
    pub source_ids: Vec<String>,
}
