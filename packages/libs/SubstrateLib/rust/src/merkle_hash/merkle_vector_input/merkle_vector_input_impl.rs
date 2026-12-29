use super::MerkleVectorInput;

impl MerkleVectorInput {
    pub fn new(model_id: String, vector_index: u32, floats: Vec<f32>) -> Self {
        Self { model_id, vector_index, floats }
    }
}
