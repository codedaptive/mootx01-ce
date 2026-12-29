//! `V2MoveMemoryRequest`: the decoded arguments of `moot_move_memory`.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2MoveMemoryRequest { pub memory_id: Uuid, pub wing: String, pub room: String, pub estate_id: Option<Uuid> }
