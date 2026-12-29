// scored_chunk.rs: `ScoredChunk`, a chunk plus its retrieval score.

use super::Chunk;

/// Chunk plus its retrieval score. Returned by hybrid retrieval.
#[derive(Debug, Clone, PartialEq)]
pub struct ScoredChunk {
    pub chunk: Chunk,
    pub score: f32,
    pub vector_score: Option<f32>,
    pub keyword_score: Option<f32>,
}

impl ScoredChunk {
    pub fn new(chunk: Chunk, score: f32) -> Self {
        ScoredChunk {
            chunk,
            score,
            vector_score: None,
            keyword_score: None,
        }
    }

    pub fn with_subscores(mut self, vector_score: Option<f32>, keyword_score: Option<f32>) -> Self {
        self.vector_score = vector_score;
        self.keyword_score = keyword_score;
        self
    }
}
