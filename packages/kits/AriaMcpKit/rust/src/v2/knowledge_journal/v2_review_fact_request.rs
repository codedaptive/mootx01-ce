//! `V2ReviewFactRequest`: the `moot_review_fact` arguments.

use uuid::Uuid;

use super::V2ReviewDecision;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2ReviewFactRequest { pub fact_id: Uuid, pub decision: V2ReviewDecision, pub note: Option<String>, pub estate_id: Option<Uuid> }
