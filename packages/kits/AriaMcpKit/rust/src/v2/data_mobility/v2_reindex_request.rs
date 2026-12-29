//! `V2ReindexRequest`: the `moot_reindex` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ReindexRequest { pub estate_id: Option<Uuid>, pub scope: String, pub wing_id: Option<Uuid>, pub lanes: String }
