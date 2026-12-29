//! `V2WriteJournalRequest`: the `moot_write_journal` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2WriteJournalRequest { pub content: String, pub entry_time_millis: Option<i64>, pub tags: Option<String>, pub estate_id: Option<Uuid> }
