use serde::{Deserialize, Serialize};

/// `score`: each passage paired with `query` through the pair scorer `model`
/// (e.g. `ms-marco-minilm-l6-cross-v1`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreRequest {
    pub model: String,
    pub query: String,
    pub passages: Vec<String>,
}
