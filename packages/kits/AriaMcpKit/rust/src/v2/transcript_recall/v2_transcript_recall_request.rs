//! `V2TranscriptRecallRequest`: the decoded arguments of transcript recall.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2TranscriptRecallRequest {
    pub query: String,
    pub estate_id: Option<Uuid>,
}
