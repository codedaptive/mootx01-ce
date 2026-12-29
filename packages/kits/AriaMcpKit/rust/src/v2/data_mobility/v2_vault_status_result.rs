//! `V2VaultStatusResult`: a vault's manifest status.

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2VaultStatusResult { pub manifest_present: bool, pub path: String, pub last_export: Option<String>, pub note_count: Option<u64> }
