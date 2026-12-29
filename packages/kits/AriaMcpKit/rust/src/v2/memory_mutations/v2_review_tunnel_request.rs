//! `V2ReviewTunnelRequest`: the decoded arguments of `moot_review_tunnel`.

use uuid::Uuid;

use super::V2TunnelDecision;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ReviewTunnelRequest { pub tunnel_id: Uuid, pub decision: V2TunnelDecision, pub note: Option<String>, pub estate_id: Option<Uuid> }
