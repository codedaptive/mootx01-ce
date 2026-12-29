// corpus_content_hit.rs: `CorpusContentHit`, one recall result.

use super::*;

/// One recall result: a canonical content ID plus fused score.
#[derive(Debug, Clone, PartialEq)]
pub struct CorpusContentHit {
    pub id: CorpusContentId,
    pub score: f32,
    pub keyword_score: Option<f32>,
    pub vector_score: Option<f32>,
    pub evidence: Option<CorpusEvidence>,
}
