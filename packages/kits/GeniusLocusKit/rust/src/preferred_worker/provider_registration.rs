// preferred_worker/provider_registration.rs — ProviderRegistration, one device's advertised
// provider.

use super::{record_revision_json, WorkerReadiness, WorkerResourceClass};
use queuekit::HLC;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderRegistration {
    pub id: String, pub device_id: String, pub task_id: String, pub package_id: String,
    pub provider_recipe_id: String, pub contract_version: i64, pub quality_profile_id: String,
    pub language_set: Vec<String>, pub shape_ids: Vec<String>, pub authorized_scope_ref: String,
    pub resource_class: WorkerResourceClass, pub readiness: WorkerReadiness,
    pub issued_at: i64, pub expires_at: i64,
    #[serde(with = "record_revision_json")]
    pub record_revision: HLC,
}
