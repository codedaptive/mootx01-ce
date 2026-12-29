//! `V2RetireFactRequest`: the `moot_retire_fact` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2RetireFactRequest { pub fact_id: Uuid, pub reason: Option<String>, pub estate_id: Option<Uuid> }
