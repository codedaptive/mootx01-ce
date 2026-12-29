//! `V2JournalEntry`: one journal entry row.

#[derive(Debug,Clone,PartialEq,Eq)] pub struct V2JournalEntry { pub agent_name:String,pub entry:String,pub written_at_millis:i64 }
