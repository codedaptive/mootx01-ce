/// Direct, typed status for a vault export manifest, read by the v2 mobility
/// lower adapter without parsing a text result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultStatusSnapshot {
    pub manifest_present: bool,
    pub path: String,
    pub last_export: Option<String>,
    pub note_count: Option<u64>,
}
