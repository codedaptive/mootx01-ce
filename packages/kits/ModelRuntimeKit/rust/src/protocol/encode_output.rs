use serde::{Deserialize, Serialize};

/// The `encode` answer: one unit vector per text, in request order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EncodeOutput {
    pub vectors: Vec<Vec<f32>>,
}
