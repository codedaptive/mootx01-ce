//! `V2FileFactRequest`: the `moot_file_fact` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2FileFactRequest { pub subject: String, pub predicate: String, pub object: String, pub source_memory_id: Option<Uuid>, pub event_time_millis: Option<i64>, pub estate_id: Option<Uuid> }
