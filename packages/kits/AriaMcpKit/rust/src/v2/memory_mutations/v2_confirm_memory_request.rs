//! `V2ConfirmMemoryRequest`: the decoded arguments of `moot_confirm_memory`.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2ConfirmMemoryRequest { pub memory_id: Uuid, pub estate_id: Option<Uuid> }
