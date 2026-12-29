//! `EstatesPayload`: the GET /api/estates envelope.

use serde::{Deserialize, Serialize};

use super::estate_payload::EstatePayload;
use crate::admin_payloads::EstateAdminPayload;

/// Envelope for GET /api/estates: the event-derived rollups plus the admin
/// section.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EstatesPayload {
    pub estates: Vec<EstatePayload>,
    /// Hosted estates with mount and optional duty states. The manager supplies
    /// the daemon section (`None` if unavailable); the HTTP route unions it with
    /// local rows, taking whole daemon rows on ASCII-case-insensitive UUID matches.
    /// The route always returns `Some`, even when both hosted lists are empty.
    pub admin: Option<EstateAdminPayload>,
}
