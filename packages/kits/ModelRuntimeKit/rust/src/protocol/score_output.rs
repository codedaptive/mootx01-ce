use serde::{Deserialize, Serialize};

/// The `score` answer: one logit per passage, in request order.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreOutput {
    pub scores: Vec<f32>,
}
