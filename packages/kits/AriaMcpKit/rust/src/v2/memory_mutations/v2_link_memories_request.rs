//! `V2LinkMemoriesRequest`: the decoded arguments of `moot_link_memories`.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2LinkMemoriesRequest {
    pub from_id: Uuid,
    pub to_id: Uuid,
    pub relationship: String,
    pub confidence: Option<String>,
    pub evidence: Option<String>,
    /// When false (absent key or explicit false), the lower creates an ACTIVE edge.
    /// When true, the lower creates a PROPOSED edge: agent-derived, awaiting user
    /// adjudication via moot_review_tunnel.
    pub proposed: bool,
    pub estate_id: Option<Uuid>,
}
