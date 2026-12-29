use uuid::Uuid;

/// The proposal flow selects server-issued opaque candidate identifiers. They
/// deliberately are neither memory nor tunnel UUIDs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ContradictionProposalRequest {
    pub analysis_ref: String,
    pub candidate_ids: Vec<String>,
    pub estate_id: Option<Uuid>,
}
