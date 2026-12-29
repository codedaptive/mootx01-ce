//! The decoded `moot_federated_recall` arguments.
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2FederatedSearchRequest {
    pub requester_estate_id: Option<Uuid>,
    pub filter: Option<String>,
    pub limit: Option<usize>,
    pub ordering: Option<String>,
    pub hydration_level: Option<String>,
}
