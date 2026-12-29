mod merkle_vector_input_impl;

/// Lightweight vector input for the hash pipeline.
///
/// substrate-lib cannot depend on synapsekit (dependency inversion), so
/// this struct captures the fields needed to serialize vectors into the
/// canonical byte format used by `leaf`.
#[derive(Debug, Clone)]
pub struct MerkleVectorInput {
    /// The embedding model identifier, used for sort ordering.
    pub model_id: String,
    /// Multi-vector index (0 for single-vector models).
    pub vector_index: u32,
    /// IEEE-754 float32 coefficients.
    pub floats: Vec<f32>,
}
