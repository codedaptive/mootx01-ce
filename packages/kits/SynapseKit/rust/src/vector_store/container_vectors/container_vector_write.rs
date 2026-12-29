//! `ContainerVectorWrite`: one write of `write_container_vectors`.

/// One write of `VectorStore::write_container_vectors`: publish a container's mean under (span
/// model, span generation, revision), or delete the vector published under one.
#[derive(Debug, Clone, PartialEq)]
pub enum ContainerVectorWrite {
    Upsert { node_id: String, span_model_id: String, span_generation: i64, revision: String,
        model_version: String, coefficients: Vec<f32> },
    Delete { node_id: String, span_model_id: String, span_generation: i64, revision: String },
}
