//! The typed result of a federated search, with its grant receipt.
use serde::Serialize;
use uuid::Uuid;

use super::V2CompactMemory;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct V2FederatedSearchData {
    pub source_estate_id: Uuid,
    pub requester_estate_id: Uuid,
    pub grant_id: Uuid,
    pub results: Vec<V2CompactMemory>,
}
