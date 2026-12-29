//! `V2WithdrawMemoryRequest`: the decoded arguments of `moot_withdraw_memory`.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2WithdrawMemoryRequest { pub memory_id: Uuid, pub reason: Option<String>, pub estate_id: Option<Uuid> }
