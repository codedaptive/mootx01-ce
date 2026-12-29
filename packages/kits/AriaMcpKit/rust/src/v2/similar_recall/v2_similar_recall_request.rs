use uuid::Uuid;

/// Decoded `moot_recall_similar` arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2SimilarRecallRequest {
    pub query: String,
    pub limit: usize,
    pub estate_id: Option<Uuid>,
}
