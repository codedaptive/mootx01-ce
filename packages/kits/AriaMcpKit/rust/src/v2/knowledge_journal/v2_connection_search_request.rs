//! `V2ConnectionSearchRequest`: the `moot_connection_search` arguments.

use uuid::Uuid;

use super::V2ConnectionDirection;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2ConnectionSearchRequest { pub memory_id: Uuid, pub relationship: Option<String>, pub direction: V2ConnectionDirection, pub limit: usize, pub estate_id: Option<Uuid> }
