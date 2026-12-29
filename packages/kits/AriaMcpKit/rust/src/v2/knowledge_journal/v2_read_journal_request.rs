//! `V2ReadJournalRequest`: the `moot_read_journal` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2ReadJournalRequest { pub limit: usize, pub before_millis: Option<i64>, pub after_millis: Option<i64>, pub estate_id: Option<Uuid> }
