// preferred_worker/work_claim.rs — WorkClaim, one metadata-only producer claim.

use super::record_revision_json;
use queuekit::HLC;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkClaim {
    pub id: String, pub source_id: String, pub work_key_digest: String, pub device_id: String,
    pub registration_id: String, pub selection_policy_revision: String,
    pub issued_at: i64, pub expires_at: i64,
    #[serde(with = "record_revision_json")]
    pub record_revision: HLC,
}
