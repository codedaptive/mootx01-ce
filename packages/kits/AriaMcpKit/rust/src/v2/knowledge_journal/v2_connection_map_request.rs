//! `V2ConnectionMapRequest`: the `moot_connection_map` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2ConnectionMapRequest { pub memory_id: Uuid, pub depth: usize, pub limit: usize, pub estate_id: Option<Uuid> }
