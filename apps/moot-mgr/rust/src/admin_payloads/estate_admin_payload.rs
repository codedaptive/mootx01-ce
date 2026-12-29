// `EstateAdminPayload`: a hosted-estate section.

use serde::{Deserialize, Serialize};

use super::EstateAdminEntry;

/// A hosted-estate section from the local admin plane, the daemon, or their union
/// in the `GET /api/estates` payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EstateAdminPayload {
    /// Hosted estates. `EstateAdmin::payload()` sorts local rows by UUID; the read
    /// route retains local order, then appends daemon-only rows in daemon order.
    pub hosted: Vec<EstateAdminEntry>,
}
